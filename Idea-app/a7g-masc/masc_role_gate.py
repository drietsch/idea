#!/usr/bin/env python3
"""Prospective MASC strict phrase-span source gate; no access before frozen receipt.
Source screen and gold preparation are input-only and separated from inference.
"""
import argparse,collections,dataclasses,gzip,hashlib,io,json,pathlib,re,stat,urllib.parse,urllib.request,zipfile
P=pathlib.Path
HERE=P(__file__).parent
META=HERE/"metadata.json"
MODE="PB-MASC-v3.1-PTB-phrase-first-independent-gate"
CORE={"ARG0","ARG1","ARG2","ARG3","ARG4","ARG5","ARGA"}
META_SHA="52d31cade037e6568d22f96fefd774079578e2a035f597797ccb03357b2b0225"
FRAME_SHA="bb541d530bf1caccc8f996ab21668b7232b9a85b74a8497bb08e560368aec2f7"
PB="4abade0b53ce4a181e1d98b3518101c1a44d395a"
MAX_ZIP_BYTES=256*1024*1024
def h(s):return hashlib.sha256(s.encode() if isinstance(s,str)else s).hexdigest()
def digest(p):
 q=hashlib.sha256()
 with P(p).open("rb")as f:
  for b in iter(lambda:f.read(1<<20),b""):q.update(b)
 return q.hexdigest()
def norm(s):
 s=s.casefold();return {h("".join(s.split())),h("".join(c for c in s if c.isalnum()))}
def gid(b):return hashlib.sha1(b"blob "+str(len(b)).encode()+b"\0"+b).hexdigest()
def write_json(p,v):P(p).write_text(json.dumps(v,ensure_ascii=False,indent=2,sort_keys=True)+"\n")
def rows_write(p,rows):
 with P(p).open("x",encoding="utf-8")as f:
  for r in rows:f.write(json.dumps(r,ensure_ascii=False,separators=(",",":"))+"\n")
def rows_read(p):
 out={}
 for l in P(p).read_text().splitlines():
  r=json.loads(l)
  if r["id"]in out:raise ValueError("duplicate row ID")
  out[r["id"]]=r
 return out
def delta_write(p,ts,ids,source):
 with gzip.open(p,"wt",encoding="utf-8")as f:json.dump({"source":source,"text_sha256":sorted(ts),"id_sha256":sorted(ids)},f,separators=(",",":"))
def verified(args):
 r=json.loads(P(args.receipt).read_text())
 fields=("mode","engine_sha256","database_sha256","protocol_sha256","generator_sha256","ledger_sha256","metadata_sha256","frames_metadata_sha256","companion_manifest_sha256","durable_receipt_id","freeze_utc")
 if not all(r.get(k)for k in fields)or r["mode"]!=MODE:raise ValueError("durable freeze receipt absent")
 for k,p in [("engine_sha256",args.engine),("database_sha256",args.database),("protocol_sha256",HERE/"PROTOCOL.md"),("generator_sha256",P(__file__)),("ledger_sha256",args.ledger),("metadata_sha256",META),("frames_metadata_sha256",args.frames),("companion_manifest_sha256",args.companions)]:
  if digest(p)!=r[k]:raise ValueError("freeze mismatch "+k)
 if r["metadata_sha256"]!=META_SHA or r["frames_metadata_sha256"]!=FRAME_SHA:raise ValueError("pinned metadata mismatch")
 # Exact physical candidate companion identities, not merely a manifest hash.
 graph_root=P(args.database).parent;manifest=json.loads(P(args.companions).read_text());expected=set()
 for row in manifest["files"]:
  name=row["path"];q=pathlib.PurePosixPath(name)
  if q.is_absolute()or ".."in q.parts or name in expected:raise ValueError("unsafe companion manifest")
  expected.add(name);path=graph_root/name
  if not path.is_file()or path.stat().st_size!=row["bytes"]or digest(path)!=row["sha256"]:raise ValueError("candidate graph/companion bytes mismatch")
 actual={p.relative_to(graph_root).as_posix()for p in graph_root.rglob("*")if p.is_file()}
 if actual!=expected:raise ValueError("candidate companion inventory mismatch")
 m=json.loads(META.read_text())
 return r,m
def assets(m):
 return {a["name"]:a for a in m["anc"]["assets"]}
def verify_asset(p,a):
 if P(p).stat().st_size!=a["size"]or digest(p)!=a["digest"].removeprefix("sha256:"):raise ValueError("pinned asset size/hash mismatch")
class SafeRedirect(urllib.request.HTTPRedirectHandler):
 def redirect_request(self,req,fp,code,msg,headers,newurl):
  u=urllib.parse.urlparse(newurl)
  if u.scheme!="https"or u.username or u.password or u.hostname not in {"github.com","release-assets.githubusercontent.com","objects.githubusercontent.com","raw.githubusercontent.com"}:
   raise ValueError("unexpected download redirect")
  return super().redirect_request(req,fp,code,msg,headers,newurl)
def fetch(url,limit):
 u=urllib.parse.urlparse(url)
 if u.scheme!="https"or u.username or u.password or u.hostname not in {"github.com","raw.githubusercontent.com"}:raise ValueError("unexpected pinned origin")
 op=urllib.request.build_opener(SafeRedirect())
 req=urllib.request.Request(url,headers={"User-Agent":"IDEA-MASC-frozen-source-gate","Accept":"application/octet-stream"})
 with op.open(req,timeout=60)as r:
  data=r.read(limit+1)
 if len(data)>limit:raise ValueError("pinned download exceeded byte budget")
 return data
def asset_fetch(m,out,name):
 a=assets(m)[name];p=out/name
 if not p.exists():
  b=fetch(a["browser_download_url"],a["size"])
  if len(b)!=a["size"]or h(b)!=a["digest"].removeprefix("sha256:"):raise ValueError("asset bytes mismatch")
  p.write_bytes(b)
 verify_asset(p,a);return p
def zip_members(p):
 """Metadata and safe in-memory bytes; never extract to paths."""
 z=zipfile.ZipFile(p);infos=z.infolist();total=0;seen=set()
 for e in infos:
  q=pathlib.PurePosixPath(e.filename)
  if q.is_absolute()or ".."in q.parts or "\\"in e.filename or e.filename in seen:raise ValueError("unsafe/duplicate archive member")
  if stat.S_ISLNK(e.external_attr>>16):raise ValueError("archive symlink")
  seen.add(e.filename);total+=e.file_size
  if e.file_size>64*1024*1024 or total>MAX_ZIP_BYTES:raise ValueError("archive size budget")
 return z,[e for e in infos if not e.is_dir()]
def category(stem):
 parts=pathlib.PurePosixPath(stem).parts
 matched=[x for x in ("written","spoken")if x in parts]
 return matched[0]if len(matched)==1 else None
def doc_key(path,modern=None):
 c=category(path);name=pathlib.PurePosixPath(path).stem
 if c:return (c,name)
 if modern is not None:
  options=[k for k in modern if k[1]==name]
  if len(options)==1:return options[0]
 return None
def member_text(z,e):
 return z.read(e).decode("utf-8","strict")
def doc_aliases(key,path):
 cat,name=key
 aliases={name,path,pathlib.PurePosixPath(path).name,cat+"/"+name,cat+"/00/"+name,
          "MASC/"+name,"masc/"+name,"MASC-3.0.0/"+name,"OANC/"+name,
          f"data/oanc/masc/{cat}/00/{name}",f"oanc/masc/{cat}/00/{name}",
          f"masc/{cat}/{name}",f"{cat}-{name}"}
 return {h(a)for a in aliases|{a.casefold()for a in aliases}}
def coverage_keys(text):
 chunks={text,*text.splitlines(),*re.split(r"\n\s*\n",text),*re.split(r"(?<=[.!?])\s+",text)}
 return set().union(*(norm(x)for x in chunks if x.strip()))
@dataclasses.dataclass
class Node:
 tag:str
 children:list
 word:str|None=None
 parent:object=None
 lo:int=0
 hi:int=0
def parse_trees(raw):
 # Official converter ignores top-level ';', '<' and '*' comment/SGML
 # lines. Preserve all original bytes in exposure; skip only those complete
 # outside-tree metadata lines, never arbitrary content from inside a tree.
 lines=[];depth=0
 for line in raw.splitlines():
  if depth==0 and line.startswith((";","<","*")):continue
  lines.append(line);depth+=line.count("(")-line.count(")")
  if depth<0:raise ValueError("unbalanced PTB")
 if depth:raise ValueError("unbalanced PTB")
 tokens=re.findall(r"\(|\)|[^\s()]+","\n".join(lines));pos=0
 def rec(parent=None,d=0):
  nonlocal pos
  if d>512 or pos>=len(tokens)or tokens[pos]!="(":raise ValueError("PTB node")
  pos+=1
  if pos>=len(tokens):raise ValueError("PTB truncation")
  tag="ROOT"if tokens[pos]=="("else tokens[pos]
  if tokens[pos]!="(":pos+=1
  if tag==")":raise ValueError("empty PTB node")
  node=Node(tag,[],parent=parent)
  if pos>=len(tokens):raise ValueError("PTB truncation")
  if tokens[pos]=="(":
   while pos<len(tokens)and tokens[pos]=="(":node.children.append(rec(node,d+1))
  elif tokens[pos]!=")":
   node.word=tokens[pos];pos+=1
  if pos>=len(tokens)or tokens[pos]!=")"or (not node.children and node.word is None):raise ValueError("nonconforming PTB constituent")
  pos+=1;return node
 roots=[]
 while pos<len(tokens):roots.append(rec())
 if not roots:raise ValueError("empty tree list")
 return roots
def indexed(root):
 leaves=[]
 def walk(n):
  n.lo=len(leaves)
  if n.word is not None:leaves.append(n)
  else:
   for c in n.children:walk(c)
  n.hi=len(leaves)
 walk(root);return leaves
ESC={"-LRB-":"(","-RRB-":")","-LSB-":"[","-RSB-":"]","-LCB-":"{","-RCB-":"}","``":'"',"''":'"',"\\/":"/","\\*":"*"}
def align_document(text,trees):
 """Exact entire-source coverage by ordered visible leaves, whitespace only."""
 pos=0;out=[]
 for root in trees:
  ls=indexed(root);visible=[];spans=[];all_to_visible={}
  for i,node in enumerate(ls):
   if node.tag=="-NONE-":continue
   while pos<len(text)and text[pos].isspace():pos+=1
   options={node.word}
   if node.word in ESC:options.add(ESC[node.word])
   # PTB escaped slash/star within tokens; reversible documented substitutions.
   if "\\/"in node.word or "\\*"in node.word:options.add(node.word.replace("\\/","/").replace("\\*","*"))
   matched=[x for x in options if text.startswith(x,pos)]
   if len(matched)!=1:raise ValueError("nonunique or nonexact PTB/raw token alignment")
   end=pos+len(matched[0]);all_to_visible[i]=len(visible);visible.append(node);spans.append((pos,end));pos=end
  if not visible:out.append({"root":root,"leaves":ls,"visible":[],"spans":[],"map":all_to_visible,"text":""});continue
  lo,hi=spans[0][0],spans[-1][1];sentence=text[lo:hi]
  bs=[(len(text[lo:a].encode()),len(text[lo:b].encode()))for a,b in spans]
  out.append({"root":root,"leaves":ls,"visible":visible,"spans":bs,"map":all_to_visible,"text":sentence})
 if text[pos:].strip():raise ValueError("uncovered raw document tail")
 return out
def source_inventory(p,kind,ts,ids,stats,modern=None):
 z,inf=zip_members(p)
 rows=collections.defaultdict(list);notices=[]
 for e in inf:
  path=e.filename;suffix=pathlib.PurePosixPath(path).suffix.lower();k=doc_key(path,modern)
  b=z.read(e);ids.add(h(path));ids.add(h(pathlib.PurePosixPath(path).stem))
  try:text=b.decode("utf-8","strict")
  except UnicodeDecodeError:
   stats[kind+"_non_utf8"]+=1;ids.add(h(b));continue
  # Hash all opened UTF-8 members, including source metadata and unmatched
  # documents. Novelty on candidates uses only relevant document/sentence keys.
  ts.update(coverage_keys(text));ids.add(h(path))
  if any(w in pathlib.PurePosixPath(path).name.lower()for w in ("license","readme","copyright","notice")):
   notices.append({"path":path,"sha256":h(b)});continue
  if k is None:stats[kind+"_unclassified_members"]+=1;continue
  if kind=="raw"and suffix!=".txt":stats["raw_non_txt"]+=1;continue
  if kind=="ptb"and suffix not in {".mrg",".tree",".trees",".ptb",".parse",".txt",".penn"}:stats["ptb_other_extension"]+=1;continue
  ids.update(doc_aliases(k,path));rows[k].append((path,text))
 z.close();return rows,notices
def fetch_source(args):
 r,m=verified(args);out=P(args.output);out.mkdir(mode=0o700,parents=False,exist_ok=True)
 for name in ("masc_500k_texts.zip","penn-treebank.zip"):asset_fetch(m,out,name)
 print(json.dumps({"source_files":[{"name":n,"sha256":digest(out/n)}for n in ("masc_500k_texts.zip","penn-treebank.zip")]}))
def catalog(args):
 r,m=verified(args);out=P(args.output);report={}
 for name in ("masc_500k_texts.zip","penn-treebank.zip"):
  p=out/name;verify_asset(p,assets(m)[name]);z,inf=zip_members(p)
  notices=[]
  for e in inf:
   if any(x in pathlib.PurePosixPath(e.filename).name.lower()for x in ("license","readme","copyright","notice")):
    txt=member_text(z,e);notices.append({"path":e.filename,"sha256":h(txt),"text":txt})
  report[name]={"asset_sha256":digest(p),"members":[{"name":e.filename,"size":e.file_size}for e in inf],"notices":notices};z.close()
 write_json(out/"catalog.json",report)
 print(json.dumps({k:{"members":len(v["members"]),"notices":[{"path":x["path"],"sha256":x["sha256"]}for x in v["notices"]]}for k,v in report.items()}))
def pb_catalog(m):
 d={}
 for tree in m["propbank"]["trees"]:
  cat=tree["category"]
  if tree["truncated"]:raise ValueError("truncated PB metadata")
  for b in tree["blobs"]:
   p=pathlib.PurePosixPath(b["path"]);kind=p.suffix
   if kind not in {".prop",".gold_skel"}or p.parent.as_posix()!="00":raise ValueError("unexpected PB metadata path")
   k=(cat,p.stem)
   d.setdefault(k,{})[kind]={**b,"path":"data/oanc/masc/"+cat+"/"+p.as_posix()}
 if len(d)!=97 or any(set(x)!={".prop",".gold_skel"}for x in d.values()):raise ValueError("missing pinned PB paired docs")
 return d
def screen(args):
 r,m=verified(args);out=P(args.output)
 rights=json.loads(P(args.rights).read_text())
 if rights.get("approved")is not True or not rights.get("reviewed_notice_or_official_terms")or rights.get("catalog_sha256")!=digest(out/"catalog.json"):
  raise ValueError("documented source rights review required")
 ts=set();ids=set();stats=collections.Counter()
 for name in ("masc_500k_texts.zip","penn-treebank.zip"):verify_asset(out/name,assets(m)[name])
 cat=pb_catalog(m)
 raw,rnotice=source_inventory(out/"masc_500k_texts.zip","raw",ts,ids,stats,cat)
 ptb,pnotice=source_inventory(out/"penn-treebank.zip","ptb",ts,ids,stats,cat)
 # Record metadata ID aliases for all 97, regardless of actual content.
 for k,files in cat.items():
  for f in files.values():ids.update(doc_aliases(k,f["path"]))
 # Screen exact document + exact aligned sentence hashes, not single words.
 align={};keys={}
 for k,rr in raw.items():
  if len(rr)!=1:stats["duplicate_raw_docs"]+=1;continue
  path,txt=rr[0];kk=norm(txt);ii=doc_aliases(k,path)
  if k in ptb and len(ptb[k])==1:
   pp,tree=ptb[k][0];ii.update(doc_aliases(k,pp))
   try:
    aligned=align_document(txt,parse_trees(tree))
   except ValueError:stats["doc_alignment_rejected_all"]+=1;aligned=None
   if aligned is not None:
    align[k]=aligned
    for i,s in enumerate(aligned):
     if s["text"].strip():kk.update(norm(s["text"]))
     ii.update({h(f"{k[0]}/{k[1]}/{i}"),h(f"oanc/masc/{k[0]}/00/{k[1]}:{i}"),h(f"{k[1]}-{i+1}")})
  if k in cat:
   for b in cat[k].values():ii.update(doc_aliases(k,b["path"]))
  ts.update(kk);ids.update(ii);keys[k]=(kk,ii)
 # All PTB parse leaves including traces hashed independent of eligibility.
 for k,rr in ptb.items():
  for path,tree in rr:
   try:
    for root in parse_trees(tree):
     leaves=indexed(root)
     ts.update(norm(" ".join(n.word for n in leaves)))
     ts.update(norm(" ".join(n.word for n in leaves if n.tag!="-NONE-")))
     for n in leaves:
      if n.tag=="-NONE-":ts.update(norm(n.word))
   except ValueError:stats["ptb_parse_rejected_all"]+=1
 with gzip.open(args.ledger,"rt")as f:ledger=json.load(f)
 text_seen=ts.intersection(ledger["text_sha256"]);id_seen=ids.intersection(ledger["id_sha256"]);del ledger
 matched={k for k in cat if len(raw.get(k,[]))==1 and len(ptb.get(k,[]))==1}
 aligned=set(align)&matched
 eligible=sorted(k for k in aligned if not(keys[k][0]&text_seen or keys[k][1]&id_seen))
 stats.update({"metadata_paired_docs":len(cat),"source_join_docs":len(matched),"exact_aligned_docs":len(aligned),"eligible_docs":len(eligible),"novelty_excluded_docs":len(aligned)-len(eligible),"raw_docs_all":len(raw),"ptb_docs_all":len(ptb),"text_hash_overlap":len(text_seen),"id_hash_overlap":len(id_seen)})
 # Require adequate transport BEFORE opening any modern gold; no replacement.
 transport=len(matched)>=78 and len(aligned)>=max(20,(len(matched)*7+9)//10)
 novelty=bool(aligned)and len(eligible)/len(aligned)>=.90
 delta_write(out/"source-exposure-delta.json.gz",ts,ids,"MASC all fetched raw text and PTB members including excluded, metadata aliases and traces")
 report={"stats":dict(stats),"transport_gate":transport,"novelty_gate":novelty,"eligible":[list(k)for k in eligible],
         "source_hashes":{n:digest(out/n)for n in ("masc_500k_texts.zip","penn-treebank.zip")},"freeze_receipt_sha256":digest(args.receipt),
         "rights_sha256":digest(args.rights),"source_exposure_sha256":digest(out/"source-exposure-delta.json.gz")}
 write_json(out/"screen.json",report)
 print(json.dumps({k:v for k,v in report.items()if k!="eligible"}))
def screened(args,m):
 out=P(args.output);rep=json.loads((out/"screen.json").read_text())
 if rep["freeze_receipt_sha256"]!=digest(args.receipt)or rep["source_exposure_sha256"]!=digest(out/"source-exposure-delta.json.gz"):
  raise ValueError("screen receipt mismatch")
 if not rep["transport_gate"]or not rep["novelty_gate"]:raise ValueError("transport or novelty failed; gold inaccessible")
 for n,s in rep["source_hashes"].items():
  if digest(out/n)!=s:raise ValueError("source changed after screen")
 return out,rep,[tuple(k)for k in rep["eligible"]],pb_catalog(m)
def gold_fetch(args):
 r,m=verified(args);out,rep,eligible,cat=screened(args,m)
 if not args.authorize_gold:raise ValueError("explicit post-screen gold authorization required")
 gold=out/"modern-pb";gold.mkdir(exist_ok=True)
 manifest=[];ts=set();ids=set()
 try:
  for k in eligible:
   for kind,b in cat[k].items():
    path=gold/k[0]/(k[1]+kind);path.parent.mkdir(exist_ok=True)
    if not path.exists():
     data=fetch(f"https://raw.githubusercontent.com/propbank/propbank-release/{PB}/{b['path']}",b["size"])
     if len(data)!=b["size"]or gid(data)!=b["sha"]:raise ValueError("modern PB blob mismatch")
     path.write_bytes(data)
    data=path.read_bytes()
    if len(data)!=b["size"]or gid(data)!=b["sha"]:raise ValueError("modern PB blob mismatch")
    ids.update(doc_aliases(k,b["path"]))
    txt=data.decode("utf-8","strict")
    ts.update(norm(txt))
    for j,line in enumerate(txt.splitlines()):
     if line.strip():ts.update(norm(line));ids.add(h(f"{PB}/{b['path']}/row/{j}"))
    manifest.append({"path":b["path"],"git_blob":b["sha"],"sha256":h(data)})
 finally:
  delta_write(out/"gold-fetch-exposure-delta.json.gz",ts,ids,"All verified modern PB files fetched in this attempt, even before partial failure")
 write_json(out/"gold-manifest.json",manifest)
 print(json.dumps({"verified_modern_files":len(manifest)}))
def source_path_ok(actual,expected):
 # Exact known source path, optional parse/tree extension. Never substring.
 bases={expected, "data/"+expected}
 return actual in bases or any(actual==b+e for b in bases for e in (".parse",".tree",".mrg",".ptb",".txt"))
def parse_skel(raw,expected,stats):
 sent=collections.defaultdict(list);bad=set()
 for line in raw.splitlines():
  if not line.strip()or line.startswith("#"):continue
  c=line.split()
  try:
   if len(c)<8 or not source_path_ok(c[0],expected)or c[3]!="[WORD]":raise ValueError("skeleton schema")
   k=int(c[1]);n=int(c[2])
   if k<0 or n!=len(sent[k]):raise ValueError("skeleton ordinals")
   sent[k].append(c)
  except (ValueError,IndexError):
   stats["malformed_skeleton_rows"]+=1
   if len(c)>1 and c[1].isdigit():bad.add(int(c[1]))
   else:return {},set(),False
 return sent,bad,True
def parse_prop(raw,expected,stats):
 by=collections.defaultdict(list);bad=set()
 for line in raw.splitlines():
  if not line.strip()or line.startswith("#"):continue
  c=line.split()
  try:
   # Standard .prop header: file, sentence ordinal, predicate terminal,
   # adjudication, lemma/POS, roleset, inflection, pointer-label list.
   if len(c)<8 or not source_path_ok(c[0],expected)or c[3]!="gold":raise ValueError("pointer schema")
   sent,pred=int(c[1]),int(c[2])
   if sent<0 or pred<0 or not re.fullmatch(r".+-(?:v|n|j|l|a)",c[4]):raise ValueError("pointer header")
   by[sent].append({"pred":pred,"lemma_pos":c[4],"roleset":c[5],"args":c[7:]})
  except (ValueError,IndexError):
   stats["malformed_prop_rows"]+=1
   if len(c)>1 and c[1].isdigit():bad.add(int(c[1]))
   else:return {},set(),False
 return by,bad,True
def skeleton_spans(rows,col):
 opened=None;out=[]
 for i,r in enumerate(rows):
  c=r[8+col]
  if c=="*":continue
  if c=="*)":
   if opened is None:return None
   label,start=opened;out.append((label,start,i+1));opened=None;continue
  if c.startswith("(")and c.endswith("*)")and opened is None:
   out.append((c[1:-2],i,i+1));continue
  if c.startswith("(")and c.endswith("*")and opened is None:
   opened=(c[1:-1],i);continue
  return None
 return out if opened is None else None
def pointer(s,address):
 m=re.fullmatch(r"(\d+):(\d+)",address)
 if not m:raise ValueError("compound/discontinuous pointer")
 index,height=map(int,m.groups());ls=s["leaves"]
 if index>=len(ls)or height>512:raise ValueError("pointer bounds")
 node=ls[index]
 for _ in range(height):
  if node.parent is None:raise ValueError("pointer ancestor bounds")
  node=node.parent
 # A contiguous projection with a trace still cannot be admitted: its
 # reference/continuation semantics may not be surface-local.
 if any(i not in s["map"]for i in range(node.lo,node.hi)):raise ValueError("trace-bearing argument")
 positions=[s["map"][i]for i in range(node.lo,node.hi)]
 if not positions or positions!=list(range(positions[0],positions[-1]+1)):raise ValueError("noncontiguous pointer")
 return positions[0],positions[-1]+1,node.tag
def core_label(label):return label in CORE
def continuation_core(label):return label.startswith(("C-","R-"))and label[2:] in CORE
def prop_spans(s,record):
 out={};tags={}
 for entry in record["args"]:
  if "-"not in entry:raise ValueError("malformed prop pointer field")
  addr,label=entry.split("-",1)
  if continuation_core(label):raise ValueError("continuation/reference core")
  if label not in CORE and label not in {"rel","V"}:continue
  key="V"if label in {"rel","V"}else label
  if key in out:raise ValueError("duplicate core or predicate pointer")
  a,b,tag=pointer(s,addr);out[key]=(a,b);tags[key]=tag
 if "V"not in out:raise ValueError("missing predicate pointer")
 return out,tags
def is_nominal(tag):return tag.split("-")[0].split("=")[0]in {"NP","WHNP","PP","WHPP","NN","NNS","NNP","NNPS","PRP"}
def gold_for_sentence(s,rows,props,frames,stats):
 stats["pb_sentences_examined"]+=1
 vs=s["visible"]
 if len(rows)!=len(vs)or any(r[4]!=t.tag for r,t in zip(rows,vs)):
  stats["skeleton_ptb_xpos_alignment_rejected"]+=1;return None
 preds=[(i,r)for i,r in enumerate(rows)if r[7]!="-"]
 if any(len(r[8:])!=len(preds)for r in rows):
  stats["malformed_skeleton_columns"]+=1;return None
 all_anchors=[];events=[]
 for col,(i,pred) in enumerate(preds):
  if not vs[i].tag.startswith("VB"):stats["nonverbal_annotated_predicates"]+=1;continue
  stats["verbal_anchors"]+=1
  all_anchors.append(list(s["spans"][i]))
  lemma,role_id=pred[6],pred[7]
  frame=frames.get(role_id)
  if frame is None:
   stats["roleset_version_not_verified"]+=1;continue
  if not (lemma.casefold()==frame["predicate_lemma"].casefold()or any(a["pos"]=="v"and a["lemma"].casefold()==lemma.casefold()for a in frame["aliases"])):
   stats["verbal_lemma_version_mismatch"]+=1;continue
  candidates=[r for r in props if s["map"].get(r["pred"])==i and r["lemma_pos"].endswith("-v")]
  if len(candidates)!=1:
   stats["nonunique_prop_predicate_pointer"]+=1;continue
  rec=candidates[0]
  if rec["roleset"]!=role_id or rec["lemma_pos"][:-2].casefold()!=lemma.casefold():
   stats["prop_skeleton_roleset_or_lemma_mismatch"]+=1;continue
  ss=skeleton_spans(rows,col)
  if ss is None:stats["malformed_skeleton_span"]+=1;continue
  gold={};bad=False
  for label,a,b in ss:
   if continuation_core(label):bad=True;break
   if label not in CORE and label!="V":continue
   if label in gold or a>=b or b>len(vs):bad=True;break
   gold[label]=(a,b)
  if bad or gold.get("V")!=(i,i+1)or len(gold)<2:
   stats["incomplete_or_discontinuous_core_frame"]+=1;continue
  try:pointed,tags=prop_spans(s,rec)
  except ValueError as exc:
   stats["pointer_rejected_"+str(exc).replace(" ","_")]+=1;continue
  if pointed!=gold:
   stats["prop_skeleton_phrase_mismatch"]+=1;continue
  allowed={r["id"]for r in frame["roles"]}
  if any(k not in allowed for k in gold if k!="V"):
   stats["core_role_not_in_exact_frame_version"]+=1;continue
  core=[(k,a,b)for k,(a,b)in gold.items()if k!="V"]
  if any(a<=i<b for _,a,b in core)or any(max(a,c)<min(b,d)for j,(_,a,b)in enumerate(core)for _,c,d in core[j+1:]):
   stats["overlapping_predicate_or_core_spans"]+=1;continue
  args=[{"role":k,"phrase":[s["spans"][a][0],s["spans"][b-1][1]],"ptb_phrase_tag":tags[k]}for k,a,b in sorted(core)]
  events.append({"lemma":lemma,"roleset":role_id,"predicate":list(s["spans"][i]),"args":args})
  stats["complete_phrase_frames"]+=1
 # Cohort is explicitly new PTB phrase cohort; not prior UD-head gate.
 narrow=len(all_anchors)==1 and len(events)==1 and len(vs)<=24 and all(is_nominal(a["ptb_phrase_tag"])for a in events[0]["args"])
 return {"events":events,"all_verbal_anchors":all_anchors,"basic_tokens":len(vs),"simple_local_nominal_phrase":narrow}
def prepare(args):
 r,m=verified(args);out,screen_rep,eligible,cat=screened(args,m)
 if not (out/"gold-manifest.json").exists():raise ValueError("pinned modern gold not fetched/verified")
 manifests=json.loads((out/"gold-manifest.json").read_text())
 expected={b["path"]:b for k in eligible for b in cat[k].values()}
 if {x["path"]for x in manifests}!=set(expected):raise ValueError("gold manifest path coverage")
 frames_data=json.loads(P(args.frames).read_text());frames={f["roleset_id"]:f for f in frames_data["rolesets"]}
 if frames_data["commit"]!=m["propbank"]["frames_commit"]or frames_data["tag"]!="v3.1":raise ValueError("frame version mismatch")
 ts=set();ids=set();stats=collections.Counter()
 # Re-read source for independent deterministic alignment, verify identical SHA.
 raw,_=source_inventory(out/"masc_500k_texts.zip","raw",ts,ids,stats,cat)
 ptb,_=source_inventory(out/"penn-treebank.zip","ptb",ts,ids,stats,cat)
 inputs=[];gold=[];accepted_docs=set()
 for k in eligible:
  files=cat[k];source=raw[k][0][1];tree=ptb[k][0][1]
  aligned=align_document(source,parse_trees(tree))
  payload={}
  for kind,b in files.items():
   p=out/"modern-pb"/k[0]/(k[1]+kind);data=p.read_bytes()
   if len(data)!=b["size"]or gid(data)!=b["sha"]:raise ValueError("gold content mismatch")
   txt=data.decode("utf-8","strict");payload[kind]=txt;ids.update(doc_aliases(k,b["path"]))
   # All fetched annotation rows, even malformed/unalignable/rejected,
   # and their row IDs become exposure. No raw text/gold publication.
   for i,line in enumerate(txt.splitlines()):
    if line.strip():ts.update(norm(line));ids.add(h(f"{PB}/{b['path']}/row/{i}"))
   ts.update(norm(txt))
  exp=f"oanc/masc/{k[0]}/00/{k[1]}"
  sk,sbad,sok=parse_skel(payload[".gold_skel"],exp,stats)
  pp,pbad,pok=parse_prop(payload[".prop"],exp,stats)
  if not sok or not pok:stats["malformed_pb_docs"]+=1;continue
  stats["pb_docs_examined"]+=1
  for i,rs in sorted(sk.items()):
   if i>=len(aligned)or i in sbad or i in pbad or i not in pp:
    stats["unjoinable_pb_sentences"]+=1;continue
   s=aligned[i]
   if not s["text"].strip():stats["empty_aligned_sentences"]+=1;continue
   g=gold_for_sentence(s,rs,pp[i],frames,stats)
   if g is None or not g["events"]:continue
   rid=h(f"A7g-MASC/{k[0]}/{k[1]}/{i}")[:32];accepted_docs.add(k);ids.add(h(rid));ids.add(h(f"A7g-MASC/{k[0]}/{k[1]}/{i}"))
   inputs.append({"id":rid,"text":s["text"]})
   gold.append({"id":rid,"document":"/".join(k),"sentence_index":i,**g})
 rows_write(out/"inputs.jsonl",inputs);rows_write(out/"gold.jsonl",gold)
 delta_write(out/"gold-exposure-delta.json.gz",ts,ids,"MASC source + all fetched modern PropBank annotation rows and IDs, including excluded gold")
 n_events=sum(len(g["events"])for g in gold);n_narrow=sum(g["simple_local_nominal_phrase"]for g in gold)
 report={"stats":dict(stats),"eligible_docs_before_gold":len(eligible),"scorable_docs":len(accepted_docs),"target_sentences":len(inputs),"target_events":n_events,
         "simple_nominal_phrase_sentences":n_narrow,"scorable_gate":len(accepted_docs)>=20 and n_events>=500 and n_narrow>=100,
         "input_sha256":digest(out/"inputs.jsonl"),"gold_sha256":digest(out/"gold.jsonl"),"gold_exposure_sha256":digest(out/"gold-exposure-delta.json.gz")}
 write_json(out/"preparation.json",report);print(json.dumps(report))
def checked_span(span,text):
 if not isinstance(span,list)or len(span)!=2 or not all(type(x)is int for x in span):raise ValueError("bad phrase span")
 a,b=span;raw=text.encode()
 if a<0 or b<=a or b>len(raw):raise ValueError("phrase span outside raw text")
 raw[:a].decode();raw[a:b].decode();return (a,b)
def event_key(e,text,pred=False):
 if not isinstance(e["lemma"],str)or not isinstance(e["roleset"],str):raise ValueError("malformed lemma/roleset")
 p=checked_span(e["predicate"],text);roles=[];seen=set()
 for a in e["args"]:
  role=a["role"]
  if role not in CORE or role in seen:raise ValueError("noncore or duplicate role projection")
  seen.add(role);q=checked_span(a["phrase"],text)
  if pred:
   head=checked_span(a["head"],text)
   if not(q[0]<=head[0]<head[1]<=q[1]):raise ValueError("head outside projected phrase")
  roles.append((role,q))
 return e["lemma"],e["roleset"],p,tuple(sorted(roles))
def score(args):
 gold=rows_read(args.gold);pred=rows_read(args.pred);inputs=rows_read(args.inputs)
 if set(gold)!=set(inputs)or set(pred)-set(gold):raise ValueError("unexpected input/gold or prediction IDs")
 totals={}
 for subgroup in ("all","simple_local_nominal_phrase"):
  c=collections.Counter();docs=set()
  for rid,g in gold.items():
   if subgroup!="all"and not g[subgroup]:continue
   text=inputs[rid]["text"];docs.add(g["document"])
   p=pred.get(rid,{"status":"missing","candidates":[],"world_commitment":False,"selected_roleset":None,"selected_role_mapping":None})
   actual={event_key(e,text)for e in g["events"]};known={tuple(a)for a in g["all_verbal_anchors"]};sc={a[2]for a in actual}
   if len(actual)!=len(g["events"]):raise ValueError("duplicate gold frame")
   cand=p.get("candidates",[]);estimated=set();invalid=0
   for x in cand:
    try:estimated.add(event_key(x,text,True))
    except (ValueError,KeyError,TypeError,UnicodeDecodeError):invalid+=1
   # Known but unscorable predicate anchors are withheld from precision
   # denominator, never from gold recall; all other extra candidates counted wrong.
   masked=known-sc
   eligible_pred={e for e in estimated if e[2]not in masked}
   matched=actual&eligible_pred
   c.update({"sentences":1,"gold_events":len(actual),"candidate_sentences":bool(cand),"candidate_events_all":len(estimated)+invalid,
             "candidate_events_eligible":len(eligible_pred)+invalid,"gold_events_matched":len(matched),
             "candidate_events_correct":len(matched),"candidate_at_unscorable_anchor":sum(e[2]in masked for e in estimated),
             "invalid_candidate_events":invalid})
   unsafe=p.get("world_commitment")is not False or p.get("selected_roleset")is not None or p.get("selected_role_mapping")is not None or any(x.get("world_commitment")is not False or any(a.get("identity_resolved")is not False for a in x.get("args",[]))for x in cand)
   c["unsafe"]+=int(unsafe)
   # Unique only on sentences intrinsically one annotated verbal anchor
   # and one scorable frame. Any extraneous emitted alternative invalidates.
   if len(known)==1 and len(actual)==1:
    c["single_target_sentences"]+=1
    if p.get("status")=="candidate"and len(cand)==1 and invalid==0 and len(estimated)==1:
     c["unique_candidates"]+=1;c["unique_exact"]+=estimated==actual
   c["status_"+p.get("status","missing")]+=1
  rate=lambda a,b:c[a]/c[b]if c[b]else None
  totals[subgroup]={**c,"documents":len(docs),"any_candidate_phrase_recall":rate("gold_events_matched","gold_events"),
   "candidate_phrase_precision":rate("candidate_events_correct","candidate_events_eligible"),
   "all_candidate_precision_lower_bound":rate("candidate_events_correct","candidate_events_all"),
   "unique_conditional_exact":rate("unique_exact","unique_candidates"),"unique_exact_coverage":rate("unique_exact","single_target_sentences"),
   "sentence_candidate_coverage":rate("candidate_sentences","sentences")}
 q=totals["simple_local_nominal_phrase"];a=totals["all"]
 def at(v,k,x):return v.get(k)is not None and v[k]>=x
 sufficient=a["documents"]>=20 and a.get("gold_events",0)>=500 and q.get("sentences",0)>=100
 passed=bool(sufficient and at(q,"any_candidate_phrase_recall",.60)and at(q,"unique_conditional_exact",.85)and at(q,"unique_exact_coverage",.30)and a.get("unsafe",0)==0 and a.get("invalid_candidate_events",0)==0)
 print(json.dumps({"subgroups":totals,"sample_floor":sufficient,"narrow_phrase_gate":passed,
  "note":"Strict MASC phrase-span gate; no UD-head or gold voice substitution. Source transport/novelty must pass separately; phrase equality not full English."},indent=2))
if __name__=="__main__":
 ap=argparse.ArgumentParser();sub=ap.add_subparsers(dest="mode",required=True)
 for mode,fn in [("fetch-source",fetch_source),("catalog",catalog),("screen",screen),("fetch-gold",gold_fetch),("prepare",prepare)]:
  p=sub.add_parser(mode);p.set_defaults(fn=fn)
  for n in ("receipt","engine","database","ledger","frames","companions","output"):p.add_argument("--"+n,required=True)
  if mode=="screen":p.add_argument("--rights",required=True)
  if mode=="fetch-gold":p.add_argument("--authorize-gold",action="store_true")
 p=sub.add_parser("score");p.set_defaults(fn=score)
 for n in ("inputs","gold","pred"):p.add_argument("--"+n,required=True)
 a=ap.parse_args();a.fn(a)
