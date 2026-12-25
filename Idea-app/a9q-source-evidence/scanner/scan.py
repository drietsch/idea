#!/usr/bin/env python3
"""A9q exact prior-exposed EWT TRAIN how-many syntax scanner.

Raw member extraction and scanning are gated by root authorization tied to
this exact source, preregistration, and passing authored mechanics receipt.
No raw DEV/TEST/other archive member, answer label, or source corpus export.
"""
from __future__ import annotations
import argparse, collections, dataclasses, hashlib, json, os, pathlib, re, stat, tempfile, time, zipfile

ARCHIVE_SHA="88e912ebf91f5b7c9e3cbc041387546d7b129d709c376804b1284e3f07495a9f"
ARCHIVE_BYTES=40326666
TRAIN_MEMBER="Idea-app/a7-staging/private/ewt/en_ewt-ud-train.conllu"
LICENSE_MEMBER="Idea-app/a7-staging/EWT-LICENSE.txt"
TRAIN_SHA="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143"
LICENSE_SHA="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7"
TRAIN_BYTES=15034493
LICENSE_BYTES=20014
COMMIT="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c"
A9P_LAYOUT_SOURCE_SHA="4e4a0a78f23fd1aadaa4444fdbd9073d137b03574d374281cbd335b4a6ecf8d1"
SOURCE_ID="ud-english-ewt-r2.18-train"
SOURCE_KIND="caller_attested_ewt_train_syntax_annotation"
SCHEMA="idea-a9q-targeted-ewt-how-many-train-v1"
PACKET_SCHEMA="idea-a9q-private-ewt-typed-source-packet-v1"
EXPECTED={"sentences":12544,"documents":540,"basic_tokens":204578}
MORPH={"Case","Definite","Number","Person","Gender","Poss","PronType","Reflex","Polarity","VerbForm","Voice","Tense","Mood"}
UPOS={"ADJ","ADP","ADV","AUX","CCONJ","DET","INTJ","NOUN","NUM","PART","PRON","PROPN","PUNCT","SCONJ","SYM","VERB","X"}
REGULAR=re.compile(r"^[1-9][0-9]*$")
MULTI=re.compile(r"^([1-9][0-9]*)-([1-9][0-9]*)$")
EMPTY=re.compile(r"^([0-9]+)\.([1-9][0-9]*)$")
REL=re.compile(r"^[a-z][a-z0-9]*(?::[a-z][a-z0-9]*)*$")
HEX=re.compile(r"^[0-9a-f]{64}$")
PUNCT_QUESTION='?'
PATH=pathlib.Path(__file__).resolve().parent

def sha(b:bytes)->str:return hashlib.sha256(b).hexdigest()
def raw(s:str)->str:return sha(s.encode("utf-8"))
def canon(v)->bytes:return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode("utf-8")
def digest(v)->str:return sha(canon(v))
def file_sha(p:pathlib.Path)->str:
    h=hashlib.sha256()
    with p.open("rb") as f:
        for b in iter(lambda:f.read(1024*1024),b""):h.update(b)
    return h.hexdigest()
def write_json(path:pathlib.Path,v)->None:
    with os.fdopen(os.open(path,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),"wb") as f:
        f.write(canon(v)+b"\n");f.flush();os.fsync(f.fileno())
def write_jsonl(path:pathlib.Path,v)->None:
    with os.fdopen(os.open(path,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),"wb") as f:
        for x in v:f.write(canon(x)+b"\n")
        f.flush();os.fsync(f.fileno())
def require(cond,reason):
    # No raw corpus field or underlying text is included in exceptions.
    if not cond:raise ValueError(reason)
def feats_parse(s):
    if s=="_":return {}
    result={}
    for v in s.split("|"):
        require(v.count("=")==1,"invalid feature field")
        k,val=v.split("=",1)
        require(k and val and k not in result,"empty/duplicate feature key")
        result[k]=val
    return dict(sorted(result.items()))

@dataclasses.dataclass(frozen=True)
class Token:
    id:int; form:str; lemma:str; upos:str; xpos:str; feats:dict; head:int; rel:str; row_sha:str
    def shape(self):return {"upos":self.upos,"xpos":self.xpos,"feats":self.feats,"morph":{k:v for k,v in self.feats.items() if k in MORPH}}
    def clazz(self):return {"upos":self.upos,"morph":{k:v for k,v in self.feats.items() if k in MORPH}}
@dataclasses.dataclass(frozen=True)
class Sentence:
    doc:str; sent:str; text:str; tokens:tuple[Token,...]; block_sha:str; annotation_sha:str; multiword:int; empty:int
    def at(self,i):return self.tokens[i-1] if i else None
    def children(self,i):return [t for t in self.tokens if t.head==i]
    def root(self):return next(t for t in self.tokens if t.head==0)
    def mark(self):return [t for t in self.tokens if t.form==PUNCT_QUESTION and t.upos=="PUNCT"]
    def terminal(self):return bool(self.tokens and self.tokens[-1].form==PUNCT_QUESTION and self.tokens[-1].upos=="PUNCT")

def iter_blocks(data:bytes):
    block=[]
    for line in data.splitlines(keepends=True):
        if line.strip():
            block.append(line)
        elif block:
            yield block,b"".join(block)+line
            block=[]
    if block:yield block,b"".join(block)
def parse_train(data:bytes):
    doc=None; docs=set(); sids=set()
    for lines,block in iter_blocks(data):
        sid=None;text=None;newdoc=None;tokens=[];multi=[];empty=[];regular_rows=[]
        for line in lines:
            body=line.rstrip(b"\r\n")
            if body.startswith(b"#"):
                if body.startswith(b"# newdoc id = "):
                    require(newdoc is None,"duplicate newdoc marker")
                    newdoc=body[len(b"# newdoc id = "):].decode("utf-8")
                    require(bool(newdoc),"empty original newdoc id")
                elif body.startswith(b"# sent_id = "):
                    require(sid is None,"duplicate sentence id marker")
                    sid=body[len(b"# sent_id = "):].decode("utf-8")
                elif body.startswith(b"# text = "):
                    require(text is None,"duplicate text marker")
                    text=body[len(b"# text = "):].decode("utf-8")
                continue
            col=body.decode("utf-8").split("\t")
            require(len(col)==10,"not ten CoNLL-U columns")
            tid,form,lemma,upos,xpos,fs,head,rel,deps,misc=col
            m=MULTI.fullmatch(tid);e=EMPTY.fullmatch(tid)
            if m:
                a,b=map(int,m.groups())
                require(a<b and head=="_" and rel=="_","invalid multiword row")
                multi.append((a,b));continue
            if e:
                require(head=="_" and rel=="_","invalid empty-node basic dependency")
                empty.append(tuple(map(int,e.groups())));continue
            require(REGULAR.fullmatch(tid) is not None,"invalid basic token id")
            require(form!="" and lemma!="" and upos in UPOS and xpos!="","invalid basic lexical fields")
            require(head=="0" or REGULAR.fullmatch(head) is not None,"invalid basic dependency head")
            require(REL.fullmatch(rel) is not None,"invalid basic dependency relation")
            tok=Token(int(tid),form,lemma,upos,xpos,feats_parse(fs),int(head),rel,sha(line))
            tokens.append(tok);regular_rows.append(line)
        if newdoc is not None:
            require(newdoc not in docs,"repeated original document boundary")
            docs.add(newdoc);doc=newdoc
        require(doc is not None and sid and sid not in sids and text is not None and tokens,"missing, repeated or empty source sentence fields")
        sids.add(sid)
        n=len(tokens)
        require([t.id for t in tokens]==list(range(1,n+1)),"noncontiguous basic ids")
        require(sum(t.head==0 for t in tokens)==1,"basic tree does not have one root")
        for t in tokens:
            require(0<=t.head<=n and t.head!=t.id and ((t.head==0)==(t.rel=="root")),"invalid root or dependency head")
            visited={t.id};h=t.head
            while h:
                require(h not in visited,"basic dependency cycle")
                visited.add(h);h=tokens[h-1].head
        used=set()
        for a,b in multi:
            require(1<=a<b<=n and not used.intersection(range(a,b+1)),"invalid/overlapping multiword range")
            used.update(range(a,b+1))
        require(len(empty)==len(set(empty)) and all(0<=a<=n for a,b in empty),"invalid/duplicate empty-node anchor")
        yield Sentence(doc,sid,text,tuple(tokens),sha(block),sha(b"".join(regular_rows)),len(multi),len(empty))

def target(t,word):return t.form.casefold()==word or t.lemma.casefold()==word
def exact_target(t,word):return t.form.casefold()==word and t.lemma.casefold()==word
def side(child,head):
    return "root" if head==0 else "before" if child<head else "after"
def head_shape(s,t):
    h=s.at(t.head)
    return {"relation":t.rel,"side":side(t.id,t.head),"shape":h.shape() if h else None}
def path_to_root(s,t):
    chain=[]
    while t:
        chain.append(t)
        t=s.at(t.head)
    return chain
def dependency_path(s,a,b):
    ca=path_to_root(s,a);cb=path_to_root(s,b);ids={t.id:i for i,t in enumerate(cb)}
    ia=next(i for i,t in enumerate(ca) if t.id in ids);ib=ids[ca[ia].id]
    path=ca[:ia+1]+list(reversed(cb[:ib]));steps=[]
    for x,y in zip(path,path[1:]):
        if x.head==y.id:steps.append({"direction":"child_to_head","relation":x.rel})
        elif y.head==x.id:steps.append({"direction":"head_to_child","relation":y.rel})
        else:raise ValueError("dependency path not a tree edge")
    return {"nodes":[t.shape() for t in path],"edges":steps,"distance":len(steps)}
def position_flags(s,a,b):
    return {"surface_adjacent":b.id==a.id+1 and a.form.casefold()=="how" and b.form.casefold()=="many",
            "lemma_adjacent":b.id==a.id+1 and a.lemma.casefold()=="how" and b.lemma.casefold()=="many",
            "adjacent":b.id==a.id+1,"both_form_lemma_exact":exact_target(a,"how") and exact_target(b,"many"),
            "question_mark_present":bool(s.mark()),"terminal_question_mark":s.terminal(),
            "how_initial":a.id==1}
def full_children(s,h):
    return [{"relation":t.rel,"side":side(t.id,h.id),"class":t.clazz(),"lexical_shape":t.shape()}
            for t in s.children(h.id) if t.rel!="punct" and t.upos!="PUNCT"]
def projected_group(s,h,family):
    require(family in ("nominal_shape","argument_shape"),"invalid projected family")
    children=full_children(s,h)
    wanted=lambda x:x["relation"] in ("amod","det") if family=="nominal_shape" else x["relation"] not in ("amod","det")
    return {"pattern":{"family":family,"head":h.clazz(),
                       "children":[{k:x[k] for k in ("relation","side","class")} for x in children if wanted(x)]},
            "full_nonpunctuation_children":children,
            "excluded_nonpunctuation_children":[x for x in children if not wanted(x)]}
def strict_layout(s,a,b):
    """Exact syntax match to frozen supplied A9p layout; not semantic scope."""
    ts=s.tokens
    if not (a.id==1 and b.id==2 and exact_target(a,"how") and exact_target(b,"many") and a.lemma=="how" and b.lemma=="many"):
        return "pair_not_exact_initial"
    if not s.terminal() or ts[-1].lemma!="?" or ts[-1].xpos!=".":
        return "no_exact_terminal_question_mark"
    if s.multiword or s.empty:return "wrapper_or_empty_node_source_layout"
    ss=ts[:-1]
    if len(ss) not in (5,6):return "unsupported_token_count"
    h=len(ss)-2;v=h+1;t=h+2 # one-based
    noun=s.at(h);verb=s.at(v);there=s.at(t)
    if a.upos!="ADV" or a.xpos!="WRB" or a.feats.get("PronType")!="Int":return "how_lexical_class"
    many_rel=None
    if b.upos=="ADJ" and b.xpos=="JJ" and b.feats.get("Degree")=="Pos":many_rel="amod"
    if b.upos=="DET" and b.xpos=="PDT" and b.feats.get("PronType")=="Ind":many_rel="det"
    if not many_rel:return "many_lexical_class"
    if noun.upos!="NOUN" or noun.xpos!="NNS" or noun.feats.get("Number")!="Plur":return "noun_class"
    if len(ss)==6:
        mod=s.at(3)
        if mod.upos!="ADJ" or mod.xpos!="JJ" or mod.feats.get("Degree")!="Pos":return "attribute_class"
    if verb.lemma!="be" or verb.upos not in ("VERB","AUX") or verb.xpos!="VBP" or any(
        verb.feats.get(k)!=val for k,val in (("VerbForm","Fin"),("Mood","Ind"),("Tense","Pres"),("Person","3"),("Number","Plur"))):
        return "predicate_class"
    if there.lemma!="there":return "there_lexeme"
    if there.upos=="PRON" and there.xpos=="EX":tr="expl";fr="expletive"
    elif there.upos=="ADV" and there.xpos=="RB":tr="advmod";fr="locative"
    else:return "there_class"
    edges={(a.id,b.id,"advmod"),(b.id,h,many_rel)}
    if len(ss)==6:edges.add((3,h,"amod"))
    if verb.upos=="VERB":
        edges.update({(h,v,"nsubj"),(t,v,tr)});root=v;frame="verbal_existential"
    else:
        edges.update({(v,h,"cop"),(t,h,tr)});root=h;frame="nominal_copular"
    actual={(x.id,x.head,x.rel) for x in ss if x.head}
    if root!=s.root().id or actual!=edges or ts[-1].head!=root or ts[-1].rel!="punct":
        return "actual_dependency_edges_differ"
    return "exact_"+fr+"_"+frame
def pair_witness(s,a,b):
    return {"doc_sha256":raw(s.doc),"sentence_sha256":raw(s.sent),"how_index":a.id,"many_index":b.id,
            "how_head":a.head,"many_head":b.head,"how_relation":a.rel,"many_relation":b.rel,
            "how_upos":a.upos,"many_upos":b.upos,"how_xpos":a.xpos,"many_xpos":b.xpos,
            "how_feats":a.feats,"many_feats":b.feats}
def pattern_list(s,a,b):
    flags=position_flags(s,a,b)
    link="how_to_many" if a.head==b.id else "many_to_how" if b.head==a.id else "common_head" if a.head==b.head and a.head else "other_path"
    pair={"how":{"shape":a.shape(),"actual_head":head_shape(s,a)},
          "many":{"shape":b.shape(),"actual_head":head_shape(s,b)},
          "link":link,"dependency_path":dependency_path(s,a,b),"position_flags":flags}
    many_argument=projected_group(s,b,"argument_shape")
    values=[("target_pair_annotated_relation",pair),
            ("many_argument_projected",many_argument["pattern"]),
            ("many_argument_projected_context",many_argument)]
    gov=s.at(b.head)
    if gov:
        values.append(("many_governor_annotated",{"shape":gov.shape(),"many_relation":b.rel,
                    "actual_head":head_shape(s,gov),"full_nonpunctuation_children":full_children(s,gov)}))
        nominal=projected_group(s,gov,"nominal_shape")
        values.append(("many_governor_nominal_projected",nominal["pattern"]))
        values.append(("many_governor_nominal_projected_context",nominal))
        higher=s.at(gov.head) or gov
        higher_argument=projected_group(s,higher,"argument_shape")
        values.append(("governor_argument_projected",higher_argument["pattern"]))
        values.append(("governor_argument_projected_context",higher_argument))
    skeleton={"nodes":[{"index":x.id,"shape":x.shape(),"head":x.head,"relation":x.rel,
                       "question_mark":x.form==PUNCT_QUESTION and x.upos=="PUNCT"} for x in s.tokens],
              "how_index":a.id,"many_index":b.id,"multiword":s.multiword>0,"empty_nodes":s.empty>0,
              "layout_class":strict_layout(s,a,b)}
    values.append(("complete_basic_dependency_skeleton",skeleton))
    return values
def read_exact_spans(s):
    if s.multiword or s.empty:return None
    pos=0;spans=[]
    for t in s.tokens:
        while pos<len(s.text) and s.text[pos].isspace():pos+=1
        if not s.text.startswith(t.form,pos):return None
        begin=pos;pos+=len(t.form)
        a=len(s.text[:begin].encode("utf-8"));b=len(s.text[:pos].encode("utf-8"))
        if a>=b or s.text.encode("utf-8")[a:b].decode("utf-8")!=t.form:return None
        spans.append((a,b))
    if any(not c.isspace() for c in s.text[pos:]):return None
    return spans
# Protected literal classes below are supplied conservative role tags only.
# None is a human-semantic label; the original UD edges remain separate.
SCOPE_MARKER={"box","boxes","each","every","all","some","any","both","per","eachother"}
LOCATION={"here","there","where","inside","outside","left","right","above","below","behind","front","near","far","between","within"}
VISIBILITY={"visible","invisible","visibility","hidden","appear","seen","see"}
NEGATION={"not","n't","no","never","none"}
def assigned_role(t,a,b,h,attr,root):
    lex=t.lemma.casefold()
    if t.id in (a.id,b.id):return "operator"
    if t.id==h.id:return "restrictor_head"
    if attr is not None and t.id==attr.id:return "attribute_modifier"
    if t.upos=="PUNCT":return "punctuation"
    if lex=="there" and t.upos=="PRON" and t.xpos=="EX" and t.rel=="expl":return "expletive"
    if lex in NEGATION or t.feats.get("Polarity")=="Neg":return "negation"
    if lex in VISIBILITY:return "visibility"
    if lex in LOCATION:return "location"
    if lex in SCOPE_MARKER or t.upos=="ADP":return "scope_marker"
    if t.upos in ("PRON","PROPN") or t.feats.get("PronType") in ("Dem","Rel","Int"):return "reference"
    if t.id==root.id and t.upos in ("VERB","AUX","ADJ"):return "predicate"
    if t.upos=="AUX" and t.rel in ("aux","aux:pass","cop"):return "auxiliary"
    if t.upos in ("CCONJ","SCONJ","PART","DET"):return "literal_syntactic"
    return "other"
def packet_candidate(s,pairs,source_metadata):
    if len(pairs)!=1:return None,"multiple_or_no_forward_target_pairs"
    a,b=pairs[0]
    if b.id!=a.id+1 or not (exact_target(a,"how") and exact_target(b,"many")):
        return None,"not_exact_adjacent_pair"
    if s.multiword or s.empty:return None,"wrapper_or_empty_node"
    if not 2<=len(s.tokens)<=24 or not 1<=len(s.text.encode("utf-8"))<=2048:
        return None,"typed_runtime_byte_or_token_budget"
    lexical_ok=lambda x:bool(x) and len(x.encode("utf-8"))<=128 and not any(ord(c)<32 or 127<=ord(c)<=159 for c in x)
    if any(not lexical_ok(t.lemma) or not lexical_ok(t.xpos) or len(t.feats)>32
           or any(not lexical_ok(k) or not lexical_ok(v) for k,v in t.feats.items()) for t in s.tokens):
        return None,"typed_runtime_lexical_budget"
    h=s.at(b.head)
    if h is None or h.upos!="NOUN":return None,"no_unique_actual_noun_governor"
    attr=[t for t in s.children(h.id) if t.upos=="ADJ" and t.rel=="amod"]
    if len(attr)>1:return None,"multiple_actual_adjective_modifiers"
    spans=read_exact_spans(s)
    if spans is None:return None,"unresolved_exact_utf8_token_spans"
    root=s.root();attribute=attr[0] if attr else None
    tokens=[{"start_byte":start,"end_byte":end,"surface":t.form,"lemma":t.lemma,"upos":t.upos,"xpos":t.xpos,
             "feats":t.feats,"role":assigned_role(t,a,b,h,attribute,root)} for t,(start,end) in zip(s.tokens,spans)]
    edges=[{"child":t.id-1,"head":t.head-1 if t.head else None,"relation":t.rel} for t in s.tokens]
    roles={t["role"] for t in tokens}
    flags={"scope":"unresolved","visibility":"explicit" if "visibility" in roles else "unresolved",
           "negation":"explicit" if "negation" in roles else "unresolved",
           "reference":"explicit" if "reference" in roles else "unresolved"}
    src={"source_id":SOURCE_ID,"source_kind":SOURCE_KIND,"artifact_sha256":TRAIN_SHA,
         "license_sha256":LICENSE_SHA,"row_sha256":raw(s.sent),"group_sha256":raw(s.doc),
         "annotation_sha256":s.annotation_sha,"typed_parse_attested":True}
    original_tokens=[{k:v for k,v in t.items() if k!="role"} for t in tokens]
    observation_id="a9q-ewt-"+raw(s.sent)
    receipt={"schema":"a9q-ewt-train-source-receipt-v1","source":src.copy(),"source_commit":COMMIT,"observation_id":observation_id,
             "source_block_sha256":s.block_sha,"original_text_sha256":raw(s.text),
             "exact_original_typed_tokens_sha256":digest(original_tokens),"exact_original_ud_edges_sha256":digest(edges),
             "supplied_roles_sha256":digest([t["role"] for t in tokens]),"supplied_flags":flags,
             "source_scan_pin":source_metadata,"raw_human_semantic_scope_attested":False,
             "label_or_answer_seen":False,"scene_membership_attested":False}
    src["source_receipt_sha256"]=digest(receipt)
    observation={"observation_id":observation_id,"sentence":s.text,"tokens":tokens,"edges":edges,**flags,"source":src,"persist_observation":True}
    # Raw text is retained only inside this private authorized packet. Aggregate
    # artifacts use separate digest-only proof entries and never copy it.
    return {"schema":PACKET_SCHEMA,"observation":observation,"source_receipt":receipt,
            "observation_sha256":digest(observation),"original_row_sha256":src["row_sha256"],
            "original_group_sha256":src["group_sha256"],"source_block_sha256":s.block_sha,
            "supplied_roles_not_original_ud_semantic_annotations":True,
            "human_scope_attested":False,"count_answer_semantics_acquired":False,"observation_written":False},"eligible_exact_private_typed_packet"

def aggregate(data:bytes,source_metadata:dict,make_packets:bool):
    c=collections.Counter({k:0 for k in ("sentences","documents","basic_tokens","multiword_rows","empty_node_rows",
        "question_mark_tokens","sentences_with_question_mark","sentences_terminal_question_mark","how_target_tokens","many_target_tokens",
        "how_surface_tokens","many_surface_tokens","how_lemma_tokens","many_lemma_tokens","sentences_how_only","sentences_many_only",
        "sentences_both_targets","forward_pairs","reversed_pairs","sentences_forward_pairs","sentences_reversed_pairs",
        "sentences_with_multiword","sentences_with_empty_nodes")});docs=set();caseproof=[];packets=[];groups={};reversed_witness=[];forward_witness=[]
    packet_reason=collections.Counter();layout_counts=collections.Counter();pair_flags=collections.Counter()
    target_sentences=set();target_docs=set();adjacent_sentences=set();adjacent_docs=set()
    reusable_core=collections.defaultdict(list)
    for s in parse_train(data):
        c["sentences"]+=1;docs.add(s.doc);c["basic_tokens"]+=len(s.tokens);c["multiword_rows"]+=s.multiword;c["empty_node_rows"]+=s.empty
        c["sentences_with_multiword"]+=bool(s.multiword);c["sentences_with_empty_nodes"]+=bool(s.empty)
        c["question_mark_tokens"]+=len(s.mark());c["sentences_with_question_mark"]+=bool(s.mark());c["sentences_terminal_question_mark"]+=s.terminal()
        how=[t for t in s.tokens if target(t,"how")];many=[t for t in s.tokens if target(t,"many")]
        c["how_target_tokens"]+=len(how);c["many_target_tokens"]+=len(many)
        c["how_surface_tokens"]+=sum(t.form.casefold()=="how" for t in how);c["many_surface_tokens"]+=sum(t.form.casefold()=="many" for t in many)
        c["how_lemma_tokens"]+=sum(t.lemma.casefold()=="how" for t in how);c["many_lemma_tokens"]+=sum(t.lemma.casefold()=="many" for t in many)
        c["sentences_how_only"]+=bool(how and not many);c["sentences_many_only"]+=bool(many and not how)
        c["sentences_both_targets"]+=bool(how and many)
        pairs=[(a,b) for a in how for b in many if a.id<b.id]
        rev=[(a,b) for a in how for b in many if a.id>b.id]
        c["forward_pairs"]+=len(pairs);c["reversed_pairs"]+=len(rev)
        c["sentences_forward_pairs"]+=bool(pairs);c["sentences_reversed_pairs"]+=bool(rev)
        for a,b in rev:reversed_witness.append(digest(pair_witness(s,a,b)))
        if not pairs:continue
        target_sentences.add(raw(s.sent));target_docs.add(raw(s.doc))
        adjacent=False
        for a,b in pairs:
            f=position_flags(s,a,b)
            for k,val in f.items():pair_flags[k]+=bool(val)
            adjacent|=f["adjacent"]
            link="how_to_many" if a.head==b.id else "many_to_how" if b.head==a.id else "common_head" if a.head==b.head and a.head else "other_path"
            c["pair_relation:"+link]+=1
            if a.head==b.id:c["how_to_many_deprel:"+a.rel]+=1
            if b.head:c["many_governor_deprel:"+b.rel]+=1
            layout=strict_layout(s,a,b);layout_counts[layout]+=1
            witness=pair_witness(s,a,b);forward_witness.append(digest(witness))
            case_id=digest({"source_block_sha256":s.block_sha,"sentence_sha256":raw(s.sent),"how_index":a.id,"many_index":b.id})
            proof={"case_id":case_id,"doc_sha256":raw(s.doc),"sentence_sha256":raw(s.sent),
                   "source_block_sha256":s.block_sha,"original_annotation_sha256":s.annotation_sha,
                   "target_row_sha256":[a.row_sha,b.row_sha],"witness":witness,"position_flags":f,
                   "strict_layout_class":layout,"pattern_refs":[]}
            for family,pattern in pattern_list(s,a,b):
                ps=digest({"family":family,"pattern":pattern})
                g=groups.setdefault(ps,{"family":family,"pattern":pattern,"occurrences":0,"docs":set(),"sents":set(),"cases":[]})
                require(g["pattern"]==pattern and g["family"]==family,"pattern digest collision")
                g["occurrences"]+=1;g["docs"].add(raw(s.doc));g["sents"].add(raw(s.sent));g["cases"].append(case_id)
                proof["pattern_refs"].append(ps)
            caseproof.append(proof)
        if adjacent:adjacent_sentences.add(raw(s.sent));adjacent_docs.add(raw(s.doc))
        if make_packets:
            packet,reason=packet_candidate(s,pairs,source_metadata)
            packet_reason[reason]+=1
            if packet:
                packets.append(packet)
                obs=packet["observation"]
                # Conservative topology group for reporting lexical diversity.
                # All protected/literal words remain exact private fingerprints,
                # while only actual NOUN/ADJ roles abstract their lemma/surface.
                token_shape=[{"role":t["role"],"upos":t["upos"],"xpos":t["xpos"],"feats":t["feats"],
                              "literal_sha256":None if t["role"] in ("restrictor_head","attribute_modifier") else raw(t["surface"])}
                             for t in obs["tokens"]]
                sig=digest({"tokens":token_shape,"edges":obs["edges"],
                            "scope":obs["scope"],"visibility":obs["visibility"],"negation":obs["negation"],"reference":obs["reference"]})
                reusable_core[sig].append(packet)
    c["documents"]=len(docs);c["target_forward_distinct_documents"]=len(target_docs);c["target_forward_distinct_sentences"]=len(target_sentences)
    c["target_adjacent_distinct_documents"]=len(adjacent_docs);c["target_adjacent_distinct_sentences"]=len(adjacent_sentences)
    # Materialize public structural groups with support hash only. Original
    # support-id membership remains in the private proof inventory.
    rows=[];private_groups=[]
    for ps,g in sorted(groups.items()):
        d=sorted(g["docs"]);se=sorted(g["sents"]);cases=sorted(g["cases"])
        rows.append({"pattern_id":ps,"family":g["family"],"pattern":g["pattern"],
                     "support":{"occurrences":g["occurrences"],"document_count":len(d),"sentence_count":len(se),
                                "document_ids_sha256":digest(d),"sentence_ids_sha256":digest(se),
                                "support_sha256":digest([d,se]),"case_ids_sha256":digest(cases),
                                "reusable_two_document_support":len(d)>=2}})
        private_groups.append({"pattern_id":ps,"doc_sha256":d,"sentence_sha256":se,"case_ids":cases})
    # Independent aggregation from flat proof refs, not group accumulators.
    refs=collections.defaultdict(list)
    for proof in caseproof:
        for ps in proof["pattern_refs"]:refs[ps].append(proof)
    require(set(refs)==set(groups),"independent pattern key mismatch")
    for row in rows:
        rr=refs[row["pattern_id"]];dd=sorted({x["doc_sha256"] for x in rr});ss=sorted({x["sentence_sha256"] for x in rr})
        jj=sorted(x["case_id"] for x in rr);z=row["support"]
        require(z["occurrences"]==len(rr) and z["document_count"]==len(dd) and z["sentence_count"]==len(ss)
                and z["support_sha256"]==digest([dd,ss]) and z["case_ids_sha256"]==digest(jj),"independent pattern support mismatch")
    topology=[]
    for sig,pp in sorted(reusable_core.items()):
        docs={x["original_group_sha256"] for x in pp};slots={}
        for x in pp:
            for i,t in enumerate(x["observation"]["tokens"]):
                if t["role"] in ("restrictor_head","attribute_modifier"):
                    slots.setdefault((i,t["role"]),set()).add(raw(t["lemma"]))
        topology.append({"topology_sha256":sig,"observations":len(pp),"distinct_original_documents":len(docs),
                         "abstract_slot_lemma_diversity":[{"index":i,"role":role,"distinct_lemma_hashes":len(v)} for (i,role),v in sorted(slots.items())],
                         "two_documents_and_each_slot_two_lemmas":len(docs)>=2 and bool(slots) and all(len(v)>=2 for v in slots.values()),
                         "observation_hashes":sorted(x["observation_sha256"] for x in pp)})
    return {"denominator":dict(sorted(c.items())),"pair_flags":dict(sorted(pair_flags.items())),
            "strict_layout_counts":dict(sorted(layout_counts.items())),"patterns":rows,"proofs":caseproof,
            "private_pattern_support":private_groups,"forward_witnesses":sorted(forward_witness),"reversed_witnesses":sorted(reversed_witness),
            "packets":packets,"packet_reasons":dict(sorted(packet_reason.items())),"typed_topology_diversity":topology}
def independent_pass(data:bytes):
    """Separate flat CoNLL-U scanner, independently target/head witness hashes."""
    c=collections.Counter({k:0 for k in ("sentences","documents","basic_tokens","multiword_rows","empty_node_rows",
        "question_mark_tokens","sentences_with_question_mark","sentences_terminal_question_mark","how_target_tokens","many_target_tokens",
        "how_surface_tokens","many_surface_tokens","how_lemma_tokens","many_lemma_tokens","sentences_how_only","sentences_many_only",
        "sentences_both_targets","forward_pairs","reversed_pairs","sentences_forward_pairs","sentences_reversed_pairs")})
    docs=set();doc=None;sid=None;rows=[];forward=[];rev=[]
    def finish():
        if not rows:return
        require(doc is not None and sid is not None,"independent source identity missing")
        c["sentences"]+=1;docs.add(doc);c["basic_tokens"]+=len(rows)
        hm=[];mm=[]
        for row in rows:
            i,f,l,u,x,fs,h,rel=row
            if f.casefold()=="?" and u=="PUNCT":c["question_mark_tokens"]+=1
            if f.casefold()=="how" or l.casefold()=="how":
                hm.append(row);c["how_target_tokens"]+=1;c["how_surface_tokens"]+=f.casefold()=="how";c["how_lemma_tokens"]+=l.casefold()=="how"
            if f.casefold()=="many" or l.casefold()=="many":
                mm.append(row);c["many_target_tokens"]+=1;c["many_surface_tokens"]+=f.casefold()=="many";c["many_lemma_tokens"]+=l.casefold()=="many"
        c["sentences_with_question_mark"]+=any(x[1]=="?" and x[3]=="PUNCT" for x in rows)
        c["sentences_terminal_question_mark"]+=rows[-1][1]=="?" and rows[-1][3]=="PUNCT"
        c["sentences_how_only"]+=bool(hm and not mm);c["sentences_many_only"]+=bool(mm and not hm);c["sentences_both_targets"]+=bool(hm and mm)
        fw=rv=0
        for a in hm:
            for b in mm:
                if a[0]==b[0]:continue
                def ff(s):return {} if s=="_" else dict(sorted(tuple(v.split("=",1)) for v in s.split("|")))
                proof={"doc_sha256":raw(doc),"sentence_sha256":raw(sid),"how_index":a[0],"many_index":b[0],
                       "how_head":a[6],"many_head":b[6],"how_relation":a[7],"many_relation":b[7],
                       "how_upos":a[3],"many_upos":b[3],"how_xpos":a[4],"many_xpos":b[4],"how_feats":ff(a[5]),"many_feats":ff(b[5])}
                if a[0]<b[0]:forward.append(digest(proof));fw+=1
                else:rev.append(digest(proof));rv+=1
        c["forward_pairs"]+=fw;c["reversed_pairs"]+=rv
        c["sentences_forward_pairs"]+=bool(fw);c["sentences_reversed_pairs"]+=bool(rv)
    for ln in data.decode("utf-8").splitlines()+[""]:
        if not ln.strip():
            finish();rows=[];sid=None;continue
        if ln.startswith("# newdoc id = "):doc=ln.split(" = ",1)[1]
        elif ln.startswith("# sent_id = "):sid=ln.split(" = ",1)[1]
        elif ln.startswith("#"):continue
        else:
            fields=ln.split("\t");i=fields[0]
            if "-" in i:c["multiword_rows"]+=1;continue
            if "." in i:c["empty_node_rows"]+=1;continue
            rows.append((int(i),fields[1],fields[2],fields[3],fields[4],fields[5],int(fields[6]),fields[7]))
    c["documents"]=len(docs)
    return {"denominator":dict(sorted(c.items())),"forward_witnesses":sorted(forward),"reversed_witnesses":sorted(rev)}
def compare_independent(a,b):
    for k,v in b["denominator"].items():require(a["denominator"].get(k)==v,"independent denominator differs: "+k)
    require(a["forward_witnesses"]==b["forward_witnesses"] and a["reversed_witnesses"]==b["reversed_witnesses"],
            "independent exact target pair annotation witness mismatch")
    return {"denominator_keys_checked":len(b["denominator"]),"exact_forward_witnesses":len(b["forward_witnesses"]),
            "exact_reversed_witnesses":len(b["reversed_witnesses"]),"exact_support_pattern_groups":len(a["patterns"]),
            "independent_denominators_match":True,"independent_pair_annotation_witnesses_match":True,
            "independent_pattern_support_reaggregation_match":True}
def authorized(args):
    a=json.loads(args.authorization.read_bytes())
    expected={"schema":"idea-a9q-ewt-train-scan-authorization-v1","root_authorized_exact_train_content_access":True,
              "root_authorized_private_target_typed_packets":True,"source_archive_sha256":ARCHIVE_SHA,
              "train_member":TRAIN_MEMBER,"license_member":LICENSE_MEMBER,"train_sha256":TRAIN_SHA,"license_sha256":LICENSE_SHA,
              "scanner_sha256":file_sha(pathlib.Path(__file__)),"preregistration_sha256":file_sha(PATH/"PREREGISTRATION.md"),
              "authored_mechanics_receipt_sha256":file_sha(PATH/"AUTHORED-MECHANICS.json")}
    require(a==expected,"exact frozen root authorization mismatch; no archive member opened")
    mech=json.loads((PATH/"AUTHORED-MECHANICS.json").read_bytes())
    require(mech.get("status")=="passed" and mech.get("scanner_sha256")==expected["scanner_sha256"] and mech.get("preregistration_sha256")==expected["preregistration_sha256"],"authored mechanics not exact passed source")
    return expected
def extract_verified(args):
    require(args.archive.stat().st_size==ARCHIVE_BYTES and file_sha(args.archive)==ARCHIVE_SHA,"wrong private source archive bytes")
    args.staging.mkdir(mode=0o700,parents=True,exist_ok=True)
    require(not any(args.staging.iterdir()),"staging directory must be empty")
    specs=[(TRAIN_MEMBER,"en_ewt-ud-train.conllu",TRAIN_BYTES,TRAIN_SHA),(LICENSE_MEMBER,"EWT-LICENSE.txt",LICENSE_BYTES,LICENSE_SHA)]
    with zipfile.ZipFile(args.archive) as z:
        for member,name,n,hexhash in specs:
            matches=[i for i in z.infolist() if i.filename==member]
            require(len(matches)==1,"not unique allowed source member")
            i=matches[0]
            require(i.file_size==n and not i.is_dir() and not stat.S_ISLNK(i.external_attr>>16),"unsafe/unexpected allowed source member")
            out=args.staging/name;h=hashlib.sha256();written=0
            with z.open(i) as src,os.fdopen(os.open(out,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),"wb") as dst:
                for chunk in iter(lambda:src.read(1024*1024),b""):
                    h.update(chunk);written+=len(chunk);require(written<=n,"source member overflow");dst.write(chunk)
                dst.flush();os.fsync(dst.fileno())
            require(written==n and h.hexdigest()==hexhash,"allowed source member byte hash mismatch")
    return args.staging/"en_ewt-ud-train.conllu"
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--authorization",type=pathlib.Path,required=True);p.add_argument("--archive",type=pathlib.Path,required=True)
    p.add_argument("--staging",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True)
    args=p.parse_args()
    auth=authorized(args) # before any archive member raw content access
    require(not args.out.exists(),"output already exists, refuse overwrite")
    train=extract_verified(args)
    data=train.read_bytes();require(len(data)==TRAIN_BYTES and sha(data)==TRAIN_SHA,"train source changed after extract")
    t=time.monotonic();a=aggregate(data,auth,True);b=independent_pass(data);proof=compare_independent(a,b)
    for k,v in EXPECTED.items():require(a["denominator"].get(k)==v,"exact prior denominator mismatch: "+k)
    require(a["denominator"]["sentences_forward_pairs"]==sum(a["packet_reasons"].values()),"target packet denominator mismatch")
    args.out.mkdir(mode=0o700,parents=True,exist_ok=False)
    source={"schema":SCHEMA,"source_id":SOURCE_ID,"source_kind":SOURCE_KIND,"commit":COMMIT,
            "artifact_sha256":TRAIN_SHA,"artifact_bytes":TRAIN_BYTES,"license_sha256":LICENSE_SHA,
            "annotation_database_license":"CC BY-SA 4.0; underlying source text separate/private",
            "public_primary_metadata":"https://github.com/UniversalDependencies/UD_English-EWT/tree/"+COMMIT,
            "split":"TRAIN previously exposed DEVELOPMENT only","a9p_layout_source_sha256":A9P_LAYOUT_SOURCE_SHA,
            "source_archive_sha256":ARCHIVE_SHA,"scanner_sha256":auth["scanner_sha256"],"preregistration_sha256":auth["preregistration_sha256"]}
    artifact={"source":source,"denominator":a["denominator"],"pair_flags":a["pair_flags"],"strict_layout_counts":a["strict_layout_counts"],
              "patterns":a["patterns"],"packet_reasons":a["packet_reasons"],
              "typed_topology_diversity":a["typed_topology_diversity"],"proof":proof,
              "raw_utterances_or_ids_in_aggregate":False,"human_scope_verified":False,"human_semantics_acquired":False,
              "count_answer_or_label_seen":False,"independent_test":False}
    write_json(args.out/"A9Q-EWT-HOW-MANY-PATTERNS.json",artifact)
    write_jsonl(args.out/"TARGET-CASE-PROOFS-private.jsonl",a["proofs"])
    write_json(args.out/"PATTERN-SUPPORT-private.json",a["private_pattern_support"])
    write_jsonl(args.out/"TYPED-EWT-HOW-MANY-private.jsonl",a["packets"])
    proof_out={"source":source,"archive_member_extraction_allowlist":[TRAIN_MEMBER,LICENSE_MEMBER],
               "all_other_archive_members_opened":False,"pattern_and_target_proof":proof,"denominator":a["denominator"],
               "pair_flags":a["pair_flags"],"strict_layout_counts":a["strict_layout_counts"],"packet_reasons":a["packet_reasons"],
               "private_typed_packets":len(a["packets"]),"distinct_private_packet_documents":len({x["original_group_sha256"] for x in a["packets"]}),
               "pattern_count":len(a["patterns"]),"reusable_pattern_count":sum(x["support"]["reusable_two_document_support"] for x in a["patterns"]),
               "targeted_topology_count":len(a["typed_topology_diversity"]),"reusable_with_slot_lemma_diversity":sum(x["two_documents_and_each_slot_two_lemmas"] for x in a["typed_topology_diversity"]),
               "files":{p.name:{"bytes":p.stat().st_size,"sha256":file_sha(p)} for p in sorted(args.out.iterdir()) if p.is_file()},
               "wall_seconds":round(time.monotonic()-t,3),"status":"passed","human_semantics_acquired":False,"raw_text_publication":False}
    write_json(args.out/"SCAN-RECEIPT.json",proof_out)
    print(json.dumps({k:v for k,v in proof_out.items() if k not in ("source","files")},ensure_ascii=False,sort_keys=True))
if __name__=="__main__":main()
