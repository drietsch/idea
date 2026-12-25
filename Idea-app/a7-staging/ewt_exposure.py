#!/usr/bin/env python3
"""Train-only source exposure delta; Python only for exact prior Unicode casefold normalization.
No text or unhashed source IDs in output. Raw and output remain private.
"""
from pathlib import Path
import gzip, hashlib, json, sys

COMMIT="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c"
SOURCE="UniversalDependencies/UD_English-EWT"
TRAIN_SHA="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143"
def h(s): return hashlib.sha256(s.encode("utf-8")).hexdigest()
raw=Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest()==TRAIN_SHA
text,idset,groups=set(),set(),set()
doc,para=[],[]
def norm(s):
    s=s.casefold()
    text.update([h("".join(s.split())),h("".join(c for c in s if c.isalnum()))])
def flush(ls):
    if ls: norm(" ".join(ls));ls.clear()
def record(kind,raw_id):
    qualified=h(f"{SOURCE}/{COMMIT}/train/{kind}/{raw_id}")
    idset.update([h(raw_id),qualified])
    if kind=="document": groups.add(qualified)
n=0
for l in raw.decode("utf-8").splitlines():
    if l.startswith("# newdoc id = "):
        flush(doc);flush(para);record("document",l.removeprefix("# newdoc id = "))
    elif l.startswith("# newpar id = "):
        flush(para);record("paragraph",l.removeprefix("# newpar id = "))
    elif l.startswith("# sent_id = "):
        record("sentence",l.removeprefix("# sent_id = "))
    elif l.startswith("# text = "):
        s=l.removeprefix("# text = ");norm(s);doc.append(s);para.append(s);n+=1
flush(doc);flush(para)
d={"source":SOURCE,"commit":COMMIT,"split":"train","source_sha256":TRAIN_SHA,
   "sentence_count":n,"count":len(text),"id_count":len(idset),"document_group_count":len(groups),
   "text_sha256":sorted(text),"id_sha256":sorted(idset),"document_group_sha256":sorted(groups),
   "normalization":"Python Unicode casefold, whitespace removal and alphanumeric-only; sentence, paragraph, document text; raw and source-qualified ID hashes"}
out=Path(sys.argv[2])
with out.open("xb") as file:
    with gzip.GzipFile(fileobj=file,mode="wb",mtime=0,filename="") as gz:
        gz.write(json.dumps(d,sort_keys=True,separators=(",",":")).encode())
print(json.dumps({k:v for k,v in d.items() if not isinstance(v,list)},sort_keys=True))
