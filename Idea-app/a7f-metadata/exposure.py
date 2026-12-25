#!/usr/bin/env python3
"""Private conservative exposure hashing only, no learned metadata extraction.

Python matches IDEA's prior Unicode casefold normalization exactly. Include all
metadata text/attributes and, conservatively, ignored in-frame example/note
text in the overlap ledger; raw example content is never written to output or
used by the Rust importer/decoder. No separate corpus or benchmark is opened.
"""
import gzip, hashlib, io, json, pathlib, sys, tarfile, xml.etree.ElementTree as ET
SOURCE="propbank/propbank-frames"
COMMIT="ccafedadc65bbb73e8b0dfff47ade8bf4ae7db3e"
ARCHIVE="2d48f102061e6c270632763bf6b9660f8c15f4e3fa0422966e5fe084bfa13198"
PREFIX=f"propbank-frames-{COMMIT}/frames/"
raw=pathlib.Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest()==ARCHIVE
h=lambda s:hashlib.sha256(s.encode("utf-8")).hexdigest()
texts=set();ids=set();groups=set();docs=0;rolesets=0;examples=0

def norm(s):
    s=s.casefold()
    if s.strip(): texts.update([h("".join(s.split())),h("".join(c for c in s if c.isalnum()))])

def ident(kind,value,qualified):
    if value:ids.update([h(value),h(f"{SOURCE}/{COMMIT}/metadata/{kind}/{qualified}")])

with tarfile.open(fileobj=io.BytesIO(raw),mode="r:gz") as ar:
    for member in sorted(ar.getmembers(),key=lambda m:m.name):
        if not member.isfile() or not member.name.startswith(PREFIX): continue
        name=member.name[len(PREFIX):]
        if "/" in name or not name.endswith(".xml"):continue
        body=ar.extractfile(member).read(); root=ET.fromstring(body);docs+=1;path="frames/"+name
        q=h(f"{SOURCE}/{COMMIT}/metadata/document/{path}");groups.add(q);ident("document",path,path);ids.add(hashlib.sha256(body).hexdigest())
        # Every text-bearing XML element/attribute is hashed, including those
        # outside admitted metadata. No examples are imported by Rust.
        for el in root.iter():
            if el.text:norm(el.text)
            if el.tail:norm(el.tail)
            for v in el.attrib.values():norm(v)
            if el.tag in ("text","note"):
                norm(" ".join(el.itertext()))
            if el.tag=="example":
                examples+=1;norm(" ".join(el.itertext()))
        norm(" ".join(root.itertext()))
        for pred in root.findall("predicate"):
            lemma=pred.get("lemma","");ident("predicate",lemma,f"{path}/{lemma}")
            for rs in pred.findall("roleset"):
                rid=rs.get("id","");rolesets+=1;ident("roleset",rid,f"{path}/{rid}")
                for j,role in enumerate(rs.findall("./roles/role")):
                    n=role.get("n","");f=role.get("f","");label="ARG"+n if n.isdigit() else "ARGM-"+f.upper()
                    ident("role",f"{rid}:{label}",f"{path}/{rid}/{j}/{label}")
                    for k,link in enumerate(role.findall("vnrole")):
                        ident("rolelink",f"{link.get('vncls','')}:{link.get('vntheta','')}",f"{path}/{rid}/{j}/{k}")
                for j,a in enumerate(rs.findall("./aliases/alias")):
                    ident("alias",(a.text or "").strip(),f"{path}/{rid}/{j}/{a.get('pos','')}")
# Authored metadata parser test probes, not external corpus.
for s in ["probe","authored lexical probe","participant","object","manner","location","thing","AUTHORED EXAMPLE MUST NOT BE IMPORTED"]:norm(s)
for q in ["probe.01","probe.02"]:ident("authored_fixture",q,q)
assert docs==7311 and rolesets==10687
out={"source":SOURCE,"commit":COMMIT,"tag":"v3.1","scope":"metadata archive; conservative hashes include ignored in-frame notes/examples; no separate corpus accessed","archive_sha256":ARCHIVE,"document_count":docs,"roleset_count":rolesets,"ignored_example_count_hashed":examples,"count":len(texts),"id_count":len(ids),"document_group_count":len(groups),"text_sha256":sorted(texts),"id_sha256":sorted(ids),"document_group_sha256":sorted(groups)}
with pathlib.Path(sys.argv[2]).open("xb") as f:
    with gzip.GzipFile(fileobj=f,mode="wb",mtime=0,filename="") as gz:gz.write(json.dumps(out,sort_keys=True,separators=(",",":")).encode())
print(json.dumps({k:v for k,v in out.items() if not isinstance(v,list)},sort_keys=True))
