#!/usr/bin/env python3
"""Independent source-only streaming oracle. Default mode is authored fixtures only.
No network, no runtime/graph, no uncompressed dump storage. Actual mode requires
explicit prospective frozen manifest + verified compressed source + free disk.
"""
from __future__ import annotations
import argparse, bz2, contextlib, hashlib, io, json, os, re, shutil, sqlite3, struct, sys, tempfile, time
from dataclasses import dataclass
from pathlib import Path
from typing import BinaryIO, Iterator, Any

SCHEMA = "idea-wikidata-lexical-oracle-v2"
RECEIPT_SCHEMA = "idea-wikidata-lexical-receipt-v2"
ASSET = {"filename":"wikidata-20261223-lexemes.json.bz2", "bytes":501_519_765,
         "md5":"bf33010491b712af1f520e9109d9f245",
         "sha1":"1549cc18a5aa4afa870f6076511b01e871e9c437",
         "edition":"20261223", "language":"Q1860", "license":"CC0-1.0"}
CAPS = {"record_bytes":8*1024**2, "chunk_bytes":256*1024, "depth":64,
        "decoded_bytes":64*1024**3, "max_records":10_000_000,"node_cap":100_000,"container_cap":4096,"raw_string_cap":65536,"number_cap":128,
        "projection_bytes":1_000_000_000, "holds_bytes":1_000_000_000,
        "index_bytes":700_000_000, "oracle_bytes":300_000_000,
        "logs_bytes":100_000_000, "total_bytes":3_700_000_000,
        "reserve_bytes":1_500_000_000, "start_free_bytes":5_200_000_000}
HEX64 = re.compile(r"[0-9a-f]{64}\Z")
LID = re.compile(r"L[1-9][0-9]{0,30}\Z")
QID = re.compile(r"Q[1-9][0-9]{0,30}\Z")
TAG = re.compile(r"en(?:-[A-Za-z0-9]{1,8})*\Z")
ROOT_FIELDS = frozenset({"type","id","language","lexicalCategory","lemmas","forms","senses","claims","lastrevid","modified","pageid","ns","title"})
FORM_FIELDS = frozenset({"id","representations","grammaticalFeatures","claims"})
SENSE_FIELDS = frozenset({"id","glosses","claims"})
WS = b" \t\r\n"
SPECIAL = re.compile(br'["{}\[\]]')
STRING_SPECIAL = re.compile(br'["\\]')
PRIMITIVE_STOP = re.compile(br'[,\]\x20\t\r\n]')

class Refusal(Exception):
    """Fixed code only. Never include a raw input string."""
    def __init__(self, code: str): self.code=code; super().__init__(code)
class DuplicateKey(Refusal): pass

def sha(b: bytes)->str: return hashlib.sha256(b).hexdigest()
def canon(v: Any)->bytes:
    try:return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(",",":")).encode("utf-8","strict")
    except (UnicodeError, ValueError, TypeError, RecursionError): raise Refusal("invalid_unicode_or_json") from None
def strict_pairs(pairs):
    d={}
    for k,v in pairs:
        if k in d: raise DuplicateKey("duplicate_decoded_json_key")
        d[k]=v
    return d
def fail_constant(_): raise Refusal("nonfinite_json_number")
def strict_load(b:bytes):
    try:
        # RFC8259 UTF-8 only; Python JSON accepts escaped lone surrogates, reject
        # them by strict canonical UTF-8 encoding of the decoded object.
        d=json.loads(b.decode("utf-8","strict"),object_pairs_hook=strict_pairs,parse_constant=fail_constant)
        canon(d)
        return d
    except DuplicateKey: raise
    except Refusal: raise
    except (ValueError,UnicodeError,RecursionError): raise Refusal("malformed_json") from None
@dataclass
class Frame:
    ordinal:int
    byte_offset:int
    byte_length:int
    raw_sha256:str
    raw:bytes|None

class Framer:
    """Independent generic array scanner (does not rely on line framing).
    Hash a bounded exact object span. Decompress chunks only, drain oversized
    entity without retaining bytes. Structural malformed input fails entire gate.
    """
    def __init__(self, stream:BinaryIO,caps:dict):
        self.stream=stream;self.caps=caps;self.buf=b"";self.pos=0;self.base=0;self.total=0;self.done=False;self.stream_digest=hashlib.sha256()
    def fill(self):
        if self.pos < len(self.buf):return True
        self.base+=len(self.buf);self.buf=self.stream.read(self.caps["chunk_bytes"]);self.pos=0
        self.total+=len(self.buf);self.stream_digest.update(self.buf)
        if self.total>self.caps["decoded_bytes"]:raise Refusal("decoded_byte_cap")
        return bool(self.buf)
    def peek(self):
        return self.buf[self.pos] if self.fill() else None
    def take(self):
        c=self.peek()
        if c is None:raise Refusal("truncated_array")
        self.pos+=1;return c
    def skip(self):
        while self.fill():
            while self.pos<len(self.buf) and self.buf[self.pos] in WS:self.pos+=1
            if self.pos<len(self.buf):return
    def frame(self,ordinal):
        self.skip();start=self.base+self.pos
        c=self.peek()
        if c is None:raise Refusal("truncated_array")
        h=hashlib.sha256();record=bytearray();length=0
        def add(bit):
            nonlocal record,length
            h.update(bit);length+=len(bit)
            if record is not None:
                if length>self.caps["record_bytes"]:record=None
                else:record.extend(bit)
        def one(): 
            c=self.take();add(bytes([c]));return c
        def advance(end):
            # exact record bytes, never outer separators
            add(self.buf[self.pos:end]);self.pos=end
        if c!=ord("{"):raise Refusal("entity_not_object")
        if c in (ord("{"),ord("[")):
            stack=[one()];quoted=False
            while stack:
                if not self.fill():raise Refusal("truncated_entity")
                p=(STRING_SPECIAL if quoted else SPECIAL).search(self.buf,self.pos)
                if p is None:advance(len(self.buf));continue
                advance(p.start());ch=one()
                if quoted:
                    if ch==ord("\\"):
                        one() # escaped byte, strict JSON parser checks validity
                    elif ch==ord('"'):quoted=False
                elif ch==ord('"'):quoted=True
                elif ch in (ord("{"),ord("[")):
                    stack.append(ch)
                    if len(stack)>self.caps["depth"]:raise Refusal("framing_depth_cap")
                elif ch in (ord("}"),ord("]")):
                    opener=stack.pop()
                    if (opener,ch) not in ((ord("{"),ord("}")),(ord("["),ord("]"))):
                        raise Refusal("mismatched_entity_bracket")
        elif c==ord('"'):
            one()
            while True:
                if not self.fill():raise Refusal("truncated_string_entity")
                p=STRING_SPECIAL.search(self.buf,self.pos)
                if p is None:advance(len(self.buf));continue
                advance(p.start());ch=one()
                if ch==ord("\\"):one()
                else:break
        else:
            while self.fill():
                p=PRIMITIVE_STOP.search(self.buf,self.pos)
                if p is None:advance(len(self.buf))
                else:advance(p.start());break
            if not length:raise Refusal("missing_array_element")
        return Frame(ordinal,start,length,h.hexdigest(),None if record is None else bytes(record))
    def __iter__(self):
        self.skip()
        if self.take()!=ord("["):raise Refusal("not_single_json_array")
        self.skip()
        if self.peek()==ord("]"):self.take();self.skip()
        else:
            n=0
            while True:
                n+=1
                if n>self.caps["max_records"]:raise Refusal("record_count_cap")
                yield self.frame(n-1)
                self.skip();c=self.take()
                if c==ord("]"):break
                if c!=ord(","):raise Refusal("invalid_array_separator")
                self.skip()
                if self.peek()==ord("]"):raise Refusal("trailing_array_comma")
            self.skip()
        if self.peek() is not None:raise Refusal("trailing_bytes_after_array")
        self.done=True

ALLOWED_TAGS=frozenset({"en","en-GB","en-US","en-CA","en-AU","en-NZ","en-IE","en-ZA","en-gb","en-us","en-ca","en-au","en-nz","en-ie","en-za"})
def lexical_token(s):
    def base(c):return "A"<=c<="Z" or "a"<=c<="z" or 0xC0<=ord(c)<=0x24F and ord(c) not in (0xD7,0xF7)
    def mark(c):return 0x300<=ord(c)<=0x36F
    if not isinstance(s,str) or not s or len(s.encode("utf-8"))>128 or not base(s[0]):return False
    for j,c in enumerate(s):
        if base(c):continue
        if mark(c) and j>0 and (base(s[j-1]) or mark(s[j-1])):continue
        if c in ("-","'","’") and 0<j<len(s)-1 and (base(s[j-1]) or mark(s[j-1])) and base(s[j+1]):continue
        return False
    return True

def source_id(v,rx=LID):return isinstance(v,str) and bool(rx.fullmatch(v))
def sub_id(v,parent,kind):
    return isinstance(v,str) and len(v)<=32 and bool(re.fullmatch(re.escape(parent)+r"-"+kind+r"[1-9][0-9]{0,30}",v))
def pointer(parts):
    return "".join("/"+str(x).replace("~","~0").replace("/","~1") for x in parts)

class Spans:
    """Independent byte span locator over a strict-parsed record.
    Unlike the value parser this never materializes excluded text subtrees.
    Records only paths that a structural projection may hold, not internal
    claims/glosses. JSON strings are lexically scanned; decoded keys determine
    exact Pointer identity. Raw spans exclude surrounding JSON delimiters.
    """
    def __init__(self,raw:bytes):
        self.raw=raw;self.p=0;self.spans={};self.nodes=0
        self.scan((),True,True,1)
        self.ws()
        if self.p!=len(raw):raise Refusal("span_parser_trailing_bytes")
    def ws(self):
        while self.p<len(self.raw) and self.raw[self.p] in WS:self.p+=1
    def char(self):
        return self.raw[self.p] if self.p<len(self.raw) else None
    def expect(self,c):
        if self.char()!=c:raise Refusal("span_parser_separator")
        self.p+=1
    def string(self):
        begin=self.p;self.expect(34)
        while True:
            m=STRING_SPECIAL.search(self.raw,self.p)
            if not m:raise Refusal("span_parser_unclosed_string")
            self.p=m.end()
            if self.p-begin>CAPS["raw_string_cap"]:raise Refusal("resource_unvalidated")
            if m.group()[0]==34:return begin,self.p
            self.p+=1
            if self.p>len(self.raw):raise Refusal("span_parser_escape")
    def child_paths(self,path):
        # Descend only where holds may refer to a particular candidate.
        if len(path)==0:return True
        if path[0]=="lemmas":return len(path)<=2
        if path[0]=="forms":
            return len(path)<=2 or len(path)==3 and path[2] in ("representations","grammaticalFeatures") or len(path)==4 and path[2]=="representations"
        if path[0]=="senses":return len(path)<=2
        return False
    def scan(self,path,keep,descend,depth):
        self.nodes+=1
        if depth>CAPS["depth"] or self.nodes>CAPS["node_cap"]:raise Refusal("resource_unvalidated")
        self.ws();begin=self.p;c=self.char()
        if c==123: # object
            self.p+=1;self.ws();count=0
            if self.char()==125:self.p+=1
            else:
                while True:
                    count+=1
                    if count>CAPS["container_cap"]:raise Refusal("resource_unvalidated")
                    self.ws();a,b=self.string()
                    key=json.loads(self.raw[a:b].decode("utf-8")) if descend else None
                    self.ws();self.expect(58);sub=path+(key,) if descend else ()
                    self.scan(sub,descend,self.child_paths(sub) if descend else False,depth+1)
                    self.ws();e=self.char();self.p+=1
                    if e==125:break
                    if e!=44:raise Refusal("span_parser_object_separator")
        elif c==91: # array
            self.p+=1;self.ws();j=0
            if self.char()==93:self.p+=1
            else:
                while True:
                    if j>=CAPS["container_cap"]:raise Refusal("resource_unvalidated")
                    sub=path+(j,) if descend else ()
                    self.scan(sub,descend,self.child_paths(sub) if descend else False,depth+1);j+=1
                    self.ws();e=self.char();self.p+=1
                    if e==93:break
                    if e!=44:raise Refusal("span_parser_array_separator")
        elif c==34:self.string()
        else:
            while self.char() is not None and self.char() not in b",]} \t\r\n":self.p+=1
            if self.p==begin:raise Refusal("span_parser_primitive")
            if c in b"-0123456789" and self.p-begin>CAPS["number_cap"]:raise Refusal("resource_unvalidated")
        if keep:self.spans[path]=(begin,self.p)
    def receipt(self,parts,reason,v,missing=False):
        span=self.spans.get(tuple(parts))
        if span is None:
            if not missing:raise Refusal("span_parser_missing_path")
            b=b""
        else:b=self.raw[span[0]:span[1]]
        return {"path_sha256":sha(pointer(parts).encode("utf-8")),"reason":reason,
                "raw_sha256":sha(b),"raw_bytes":len(b),
                "entry_count":len(v) if isinstance(v,(dict,list)) else None}

def raw_hold(f,reason,count=None):
    return {"path_sha256":sha(b""),"reason":reason,
            "raw_sha256":f.raw_sha256,"raw_bytes":f.byte_length,"entry_count":count}
def receipt(f,lid=None,lang=None,disposition="held",projection=None,holds=()):
    ordered=sorted(holds,key=lambda h:(h["path_sha256"],h["reason"],h["raw_sha256"]))
    return {"schema":RECEIPT_SCHEMA,"ordinal":f.ordinal,"raw_sha256":f.raw_sha256,"raw_bytes":f.byte_length,
            "lexeme_id":lid,"language":lang,"disposition":disposition,
            "projection":projection,"holds":ordered}
def whole_hold(f,reason,lid=None,lang=None,count=None,disposition="held"):
    return receipt(f,lid,lang,disposition,None,[raw_hold(f,reason,count)])
def add_unknown(v,path,allowed,hs,sp):
    for k in sorted(set(v)-allowed):
        hs.append(sp.receipt(path+[k],"unknown_field",v[k]))
def claims(v,path,hs,sp):
    if "claims" in v:hs.append(sp.receipt(path+["claims"],"excluded_claims",v["claims"]))
def parse_token_map(value,path,hs,sp):
    out=[]
    if not isinstance(value,dict):
        hs.append(sp.receipt(path,"invalid_variant_map",value,missing=tuple(path) not in sp.spans));return out
    if not value:hs.append(sp.receipt(path,"empty_variant_map",value))
    for tag,v in sorted(value.items(),key=lambda z:z[0].encode("utf-8")):
        field=path+[tag]
        if isinstance(v,dict):add_unknown(v,field,{"language","value"},hs,sp)
        if not isinstance(v,dict) or set(v)!={"language","value"} or v.get("language")!=tag or not isinstance(v.get("value"),str):
            hs.append(sp.receipt(field,"invalid_variant",v));continue
        if tag not in ALLOWED_TAGS:
            hs.append(sp.receipt(field,"unsupported_tag",v));continue
        if not lexical_token(v["value"]):
            hs.append(sp.receipt(field,"held_lexical_token",v));continue
        out.append({"tag":tag,"value":v["value"]})
    return out
def gloss_shape(g):
    return isinstance(g,dict) and bool(g) and all(0<len(k.encode("utf-8"))<=64
        and all(part and part.isascii() and part.isalnum() for part in k.split("-"))
        and isinstance(v,dict) and set(v)=={"language","value"}
        and v.get("language")==k and isinstance(v.get("value"),str) and bool(v["value"]) for k,v in g.items())
def inspect(f,duplicate_ids=frozenset()):
    if f.raw is None:return whole_hold(f,"resource_unvalidated",disposition="oversized_unvalidated")
    sp=Spans(f.raw)
    d=strict_load(f.raw)
    if not isinstance(d,dict):raise Refusal("entity_not_object")
    lid=d.get("id");lang=d.get("language")
    lid=lid if source_id(lid) else None;lang=lang if source_id(lang,QID) else None
    if lid is not None and lid in duplicate_ids:return whole_hold(f,"duplicate_identity",lid,lang,len(d),"duplicate_identity")
    if lid is None or lang is None or d.get("type")!="lexeme":
        return whole_hold(f,"invalid_record_identity_or_language",lid,lang,len(d))
    if lang!="Q1860":return whole_hold(f,"non_english",lid,lang,len(d),"non_english")
    hs=[]
    known={"type","id","language","lexicalCategory","lemmas","forms","senses","claims","lastrevid","modified"}
    # V2: tolerate only the three documented optional metadata fields.
    # Never carry their values into any lexical projection. Each present field
    # independently receives a raw-span hold, even on a record held for another reason.
    metadata_fields={"pageid","ns","title"}
    known=known|metadata_fields
    add_unknown(d,[],known,hs,sp);claims(d,[],hs,sp)
    metadata_valid=True
    for field in sorted(metadata_fields & d.keys()):
        value=d[field]
        if field=="pageid":
            valid=type(value) is int and 0<value<=2**64-1
        elif field=="ns":
            valid=type(value) is int and value==146
        else:
            valid=type(value) is str and value.isascii() and len(value)<=39 and value=="Lexeme:"+lid
        hs.append(sp.receipt([field],"excluded_page_metadata" if valid else "invalid_page_metadata",value))
        metadata_valid=metadata_valid and valid
    cat=d.get("lexicalCategory")
    if not source_id(cat,QID):hs.append(sp.receipt(["lexicalCategory"],"invalid_category",cat,missing="lexicalCategory" not in d));cat=None
    lemma=parse_token_map(d.get("lemmas"),["lemmas"],hs,sp)
    fs=d.get("forms");ss=d.get("senses")
    if not isinstance(fs,list):hs.append(sp.receipt(["forms"],"invalid_forms_array",fs,missing="forms" not in d))
    if not isinstance(ss,list):hs.append(sp.receipt(["senses"],"invalid_senses_array",ss,missing="senses" not in d))
    def children(kind,fields):
        key="forms" if kind=="F" else "senses";xs=d.get(key);out=[]
        if not isinstance(xs,list):return out
        counts={}
        for x in xs:
            if isinstance(x,dict) and sub_id(x.get("id"),lid,kind):counts[x["id"]]=counts.get(x["id"],0)+1
        for j,x in enumerate(xs):
            path=[key,j]
            invalid="invalid_form" if kind=="F" else "invalid_sense"
            duplicate="duplicate_form_id" if kind=="F" else "duplicate_sense_id"
            if not isinstance(x,dict):hs.append(sp.receipt(path,invalid,x));continue
            add_unknown(x,path,fields,hs,sp);claims(x,path,hs,sp)
            valid_id=sub_id(x.get("id"),lid,kind)
            duplicate_id=valid_id and counts[x["id"]]>1
            if kind=="F":
                reps=parse_token_map(x.get("representations"),path+["representations"],hs,sp)
                gf=x.get("grammaticalFeatures");features=[];good=True
                if not isinstance(gf,list):
                    hs.append(sp.receipt(path+["grammaticalFeatures"],"invalid_feature_list",gf,missing="grammaticalFeatures" not in x));good=False
                elif not gf:
                    hs.append(sp.receipt(path+["grammaticalFeatures"],"empty_feature_list",gf));good=False
                else:
                    gcounts={}
                    for y in gf:
                        if source_id(y,QID):gcounts[y]=gcounts.get(y,0)+1
                    for a,y in enumerate(gf):
                        if not source_id(y,QID):hs.append(sp.receipt(path+["grammaticalFeatures",a],"invalid_feature_id",y));good=False
                        elif gcounts[y]>1:hs.append(sp.receipt(path+["grammaticalFeatures",a],"duplicate_feature_id",y));good=False
                        else:features.append(y)
                if duplicate_id:hs.append(sp.receipt(path,duplicate,x));continue
                if valid_id and not set(x)-fields and reps and good:
                    out.append({"id":x["id"],"representations":reps,"grammatical_features":features})
                else:hs.append(sp.receipt(path,invalid,x))
            else:
                g=x.get("glosses")
                hs.append(sp.receipt(path+["glosses"],"excluded_glosses",g,missing="glosses" not in x))
                if duplicate_id:hs.append(sp.receipt(path,duplicate,x));continue
                if valid_id and not set(x)-fields and gloss_shape(g):out.append({"id":x["id"]})
                else:hs.append(sp.receipt(path,invalid,x))
        return out
    forms=children("F",FORM_FIELDS);senses=children("S",SENSE_FIELDS)
    rev=None;modified=None
    if "lastrevid" in d:
        if type(d["lastrevid"]) is int and 0<d["lastrevid"]<=2**64-1:rev=d["lastrevid"]
        else:hs.append(sp.receipt(["lastrevid"],"invalid_revision",d["lastrevid"]))
    if "modified" in d:
        if isinstance(d["modified"],str) and re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z",d["modified"]):modified=d["modified"]
        else:hs.append(sp.receipt(["modified"],"invalid_modified",d["modified"]))
    if set(d)-known or not metadata_valid or cat is None or not lemma or not isinstance(fs,list) or not isinstance(ss,list):
        return receipt(f,lid,lang,"held",None,hs+[sp.receipt([],"record_schema_or_identity",d)])
    return receipt(f,lid,lang,"candidate",{"id":lid,"language":lang,"lexical_category":cat,
                      "lemmas":lemma,"forms":forms,"senses":senses,"lastrevid":rev,"modified":modified},hs)
def indexable_id(f):
    if f.raw is None:raise Refusal("oversized_identity_census_incomplete")
    Spans(f.raw)
    d=strict_load(f.raw)
    return d.get("id") if isinstance(d,dict) and source_id(d.get("id")) else None

class StrictBzReader:
    """Bounded bzip2 stream reader, including concatenated complete members.
    Unlike convenience BZ2File, never silently ignore trailing garbage.
    """
    def __init__(self,source:BinaryIO):
        self.src=source;self.decoder=None;self.pending=b"";self.finished=False;self.members=0
    def read(self,n):
        out=bytearray()
        while len(out)<n and not self.finished:
            if self.decoder is None:
                if not self.pending:self.pending=self.src.read(256*1024)
                if not self.pending:
                    if self.members==0:raise Refusal("empty_compressed_source")
                    self.finished=True;break
                self.decoder=bz2.BZ2Decompressor()
            if self.decoder.needs_input:
                data=self.pending or self.src.read(256*1024);self.pending=b""
                if not data:raise Refusal("truncated_compressed_member")
            else:data=b""
            try:out.extend(self.decoder.decompress(data,max_length=n-len(out)))
            except (OSError,ValueError,EOFError):raise Refusal("invalid_compressed_member") from None
            if self.decoder.eof:
                self.pending=self.decoder.unused_data;self.decoder=None;self.members+=1
        return bytes(out)
@contextlib.contextmanager
def frame_stream(path:Path,caps):
    with path.open("rb") as source:yield Framer(StrictBzReader(source),caps)

def exact_asset(path):
    if path.name!=ASSET["filename"] or path.stat().st_size!=ASSET["bytes"]:raise Refusal("asset_name_or_size_mismatch")
    h1=hashlib.sha1();hm=hashlib.md5();h256=hashlib.sha256()
    with path.open("rb") as f:
        for b in iter(lambda:f.read(1024**2),b""):h1.update(b);hm.update(b);h256.update(b)
    if h1.hexdigest()!=ASSET["sha1"] or hm.hexdigest()!=ASSET["md5"]:raise Refusal("publisher_checksum_mismatch")
    return h256.hexdigest()

def validate_freeze(freeze_path:Path,asset:Path,output:Path,compare_path:Path,census_path:Path):
    # This is a prospective custody gate, not authority to fetch anything.
    f=strict_load(freeze_path.read_bytes())
    if not isinstance(f,dict) or f.get("schema")!="idea-wikidata-lexical-custody-freeze-v1" or f.get("asset")!=ASSET:
        raise Refusal("invalid_prospective_freeze")
    for k in ("notice_sha256","asset_pin_sha256","oracle_sha256","candidate_sha256","graph_sha256","exposure_sha256","scope_sha256"):
        if not isinstance(f.get(k),str) or not HEX64.fullmatch(f[k]):raise Refusal("incomplete_prospective_freeze")
    if f.get("notice_sha256")!="657a168017e74fe71599948a2e0fa3a7ae9bb15fcdd5afca6f9a890dd71c99c6" or f.get("asset_pin_sha256")!="8a22d06c1a6c3fb4614c19d372e51e4ff63df945231cf5d734510d5e8d0b1ac9":raise Refusal("source_notice_or_pin_changed")
    if f["oracle_sha256"]!=sha(Path(__file__).read_bytes()) or f.get("caps")!=CAPS:
        raise Refusal("oracle_or_caps_not_frozen")
    if f.get("authorization")!="separate_parent_authorized_exact_private_acquisition":raise Refusal("acquisition_not_authorized")
    if output.exists():raise Refusal("output_directory_exists")
    if output.parent.resolve()!=asset.parent.resolve() or compare_path.parent.resolve()!=asset.parent.resolve() or census_path.parent.resolve()!=asset.parent.resolve() or freeze_path.parent.resolve()!=asset.parent.resolve() or f.get("custody_directory_only") is not True:raise Refusal("source_output_compare_must_share_dedicated_custody_directory")
    if asset.is_symlink() or compare_path.is_symlink() or census_path.is_symlink() or not compare_path.is_file() or not census_path.is_file():raise Refusal("non_regular_custody_input")
    comparison_bytes=compare_path.stat().st_size
    if comparison_bytes>CAPS["projection_bytes"]+CAPS["holds_bytes"]:raise Refusal("candidate_receipt_budget")
    if census_path.stat().st_size>CAPS["index_bytes"] or census_path.stat().st_size%81:raise Refusal("candidate_census_budget_or_shape")
    # At post-download stage asset is already disk-accounted; require remaining
    # staging budget + reserve, and predownload free-space receipt separately.
    if type(f.get("predownload_free_bytes")) is not int or f["predownload_free_bytes"]<CAPS["start_free_bytes"]:raise Refusal("predownload_free_space_gate")
    existing=directory_bytes(output.parent)
    if existing>CAPS["total_bytes"] or shutil.disk_usage(output.parent).free<CAPS["total_bytes"]-existing+CAPS["reserve_bytes"]:raise Refusal("postdownload_free_space_gate")
    return f,exact_asset(asset)

def directory_bytes(path):
    used=0
    for x in path.glob("**/*"):
        if x.is_symlink():raise Refusal("symlink_in_dedicated_custody_directory")
        if x.is_file():used+=x.stat().st_size
    return used
def budget_check(path,caps,asset_size=0):
    used=directory_bytes(path)
    if used+asset_size>caps["total_bytes"]:raise Refusal("custody_disk_cap")
    if shutil.disk_usage(path).free<caps["reserve_bytes"]:raise Refusal("live_free_space_reserve")

def run_oracle(path:Path,out:Path,caps,source_sha,fixture=False,compare_path=None,census_path=None):
    """Two-pass exact ID duplicate index, then streaming receipts. No source body output.
    Actual mode remains disabled without validated freeze; fixture mode authored bzip2 only.
    """
    if not fixture:raise Refusal("v2_actual_mode_not_authorized")
    if path.stat().st_size>1_000_000:raise Refusal("v2_authored_input_bound")
    if sha(path.read_bytes())!=source_sha:raise Refusal("v2_authored_input_hash")
    comparison_bytes=compare_path.stat().st_size if compare_path is not None else 0
    external_bytes=path.stat().st_size+comparison_bytes
    out.mkdir(exist_ok=False); db=out/"id-index.sqlite3";conn=sqlite3.connect(db)
    conn.execute("PRAGMA journal_mode=DELETE");conn.execute("PRAGMA temp_store=FILE")
    page_size=conn.execute("PRAGMA page_size").fetchone()[0]
    # Bound DB bytes conservatively at half total index budget to reserve rollback journal.
    conn.execute("PRAGMA max_page_count="+str(caps["index_bytes"]//2//page_size))
    conn.execute("CREATE TABLE ids(id TEXT PRIMARY KEY COLLATE BINARY, count INTEGER NOT NULL)")
    n=0;oversized=0;seen=0;first_stream=None;first_stream_bytes=None;census_digest=hashlib.sha256()
    try:
        with contextlib.ExitStack() as stack:
            frames=stack.enter_context(frame_stream(path,caps))
            census=stack.enter_context(census_path.open("rb")) if census_path is not None else None
            for f in frames:
                n+=1;parsed=1
                try:lid=indexable_id(f)
                except Refusal as e:
                    if e.code not in ("oversized_identity_census_incomplete","resource_unvalidated"):raise
                    oversized+=1;parsed=0
                    with (out/"unvalidated.jsonl").open("ab") as z:
                        z.write(canon(whole_hold(f,"resource_unvalidated",disposition="oversized_unvalidated"))+b"\n")
                    if (out/"unvalidated.jsonl").stat().st_size>caps["holds_bytes"]:raise Refusal("unvalidated_hold_cap")
                    lid=None
                row=struct.pack(">QQ",f.ordinal,f.byte_length)+bytes.fromhex(f.raw_sha256)+(lid.encode("ascii") if lid else b"").ljust(32,b"\0")+bytes([parsed])
                if len(row)!=81:raise Refusal("census_internal_row_width")
                if census is not None and census.read(81)!=row:raise Refusal("exact_candidate_census_mismatch")
                census_digest.update(row)
                if lid is not None:conn.execute("INSERT INTO ids VALUES(?,1) ON CONFLICT(id) DO UPDATE SET count=count+1",(lid,))
                if n%2048==0:
                    conn.commit()
                    if db.stat().st_size>caps["index_bytes"]:raise Refusal("duplicate_index_cap")
                    if not fixture:budget_check(out.parent,caps)
            if not frames.done:raise Refusal("incomplete_first_pass")
            if census is not None and census.read(1):raise Refusal("candidate_census_extra_bytes")
            first_stream=frames.stream_digest.hexdigest();first_stream_bytes=frames.total
        conn.commit()
        if db.stat().st_size>caps["index_bytes"]:raise Refusal("duplicate_index_cap")
        if oversized:raise Refusal("incomplete_identity_census_resource_holds")
        valid_ids=conn.execute("SELECT COALESCE(SUM(count),0) FROM ids").fetchone()[0]
        duplicate_ids=0;duplicate_occurrences=0;duplicate_digest=hashlib.sha256()
        for lid,count in conn.execute("SELECT id,count FROM ids WHERE count>1 ORDER BY id COLLATE BINARY"):
            duplicate_ids+=1;duplicate_occurrences+=count
            duplicate_digest.update(lid.encode("ascii").ljust(32,b"\0"))
        counts={};reasons={};lang_counts={"Q1860":0,"other_valid_QID":0,"unknown":0};digest=hashlib.sha256();rbytes=0;hbytes=0;seen=0
        # No all-entity set in memory. Compare by source ordinal, exact receipt bytes.
        with contextlib.ExitStack() as stack:
            dest=stack.enter_context((out/"records.jsonl").open("xb")) if compare_path is None else None
            reference=stack.enter_context(compare_path.open("rb")) if compare_path is not None else None
            frames=stack.enter_context(frame_stream(path,caps))
            for f in frames:
                seen+=1;lid=indexable_id(f);dup=frozenset()
                if lid is not None:
                    q=conn.execute("SELECT count FROM ids WHERE id=?",(lid,)).fetchone()
                    if q is None:raise Refusal("first_second_pass_index_mismatch")
                    if q[0]>1:dup=frozenset({lid})
                rec=inspect(f,dup);b=canon(rec)+b"\n"
                projection_len=len(canon(rec["projection"]))
                rbytes+=projection_len;hbytes+=len(b)-projection_len
                if rbytes>caps["projection_bytes"] or hbytes>caps["holds_bytes"]:raise Refusal("receipt_disk_budget")
                if reference is not None:
                    y=reference.readline(caps["record_bytes"]*8+1)
                    if y!=b:raise Refusal("exact_candidate_receipt_mismatch")
                else:dest.write(b)
                digest.update(b)
                counts[rec["disposition"]]=counts.get(rec["disposition"],0)+1
                lang_counts["unknown" if rec["language"] is None else "Q1860" if rec["language"]=="Q1860" else "other_valid_QID"]+=1
                for h in rec["holds"]:reasons[h["reason"]]=reasons.get(h["reason"],0)+1
                if seen%2048==0 and not fixture:budget_check(out.parent,caps)
            if not frames.done or seen!=n or sum(counts.values())!=n or sum(lang_counts.values())!=n:raise Refusal("incomplete_second_pass")
            if frames.stream_digest.hexdigest()!=first_stream or frames.total!=first_stream_bytes:raise Refusal("first_second_stream_digest_mismatch")
            if reference is not None and reference.read(1):raise Refusal("candidate_receipt_extra_bytes")
        if not fixture:
            budget_check(out.parent,caps)
            if exact_asset(path)!=source_sha:raise Refusal("source_changed_after_oracle")
        if compare_path is not None and compare_path.stat().st_size!=comparison_bytes:raise Refusal("candidate_receipt_size_changed")
        result={"schema":SCHEMA,"source_sha256":source_sha,"denominator":n,"statuses":counts,"languages":lang_counts,"hold_reasons":reasons,"decompressed_sha256":first_stream,"decompressed_bytes":first_stream_bytes,"census_sha256":census_digest.hexdigest(),"census_bytes":n*81,"receipt_sha256":digest.hexdigest(),"ndjson_bytes":rbytes+hbytes,"projection_bytes":rbytes,"receipt_bytes":hbytes,"valid_ids":valid_ids,"duplicate_distinct_ids":duplicate_ids,"duplicate_source_occurrences":duplicate_occurrences,"duplicate_index_sha256":duplicate_digest.hexdigest(),"hold_rows":sum(reasons.values()),"complete":True,"fixture_only":fixture,"exact_candidate_receipt_match":compare_path is not None,"exact_candidate_census_match":census_path is not None}
        (out/"SUMMARY.json").write_bytes(canon(result)+b"\n")
        return result
    except Exception:
        # Never a complete summary on failure.
        (out/"INCOMPLETE.json").write_bytes(canon({"schema":SCHEMA,"complete":False,"source_sha256":source_sha,"reason":"source_or_budget_refusal","first_pass_records_observed":n,"second_pass_records_observed":seen,"unvalidated_resource_records":oversized,"first_pass_stream_sha256":first_stream,"first_pass_stream_bytes":first_stream_bytes})+b"\n")
        raise
    finally:conn.close()

def compare_receipts(oracle_path,candidate_path,expected_count):
    n=0;h=hashlib.sha256()
    with Path(oracle_path).open("rb") as a, Path(candidate_path).open("rb") as b:
        while True:
            x=a.readline(CAPS["record_bytes"]*8+1);y=b.readline(CAPS["record_bytes"]*8+1)
            if not x and not y:break
            if len(x)>CAPS["record_bytes"]*8 or len(y)>CAPS["record_bytes"]*8 or not x.endswith(b"\n") or not y.endswith(b"\n"):
                raise Refusal("receipt_line_cap_or_truncation")
            # Require both exact canonical serialization, not loose normalization.
            if canon(strict_load(x))+b"\n"!=x or canon(strict_load(y))+b"\n"!=y or x!=y:
                raise Refusal("exact_receipt_mismatch")
            h.update(x);n+=1
    if n!=expected_count:raise Refusal("receipt_denominator_mismatch")
    return {"verified":True,"count":n,"sha256":h.hexdigest()}

def main():
    raise Refusal("v2_authored_test_entry_only")
if __name__=="__main__":
    try:main()
    except Refusal as e:print(json.dumps({"complete":False,"reason":e.code}),file=sys.stderr);sys.exit(2)
