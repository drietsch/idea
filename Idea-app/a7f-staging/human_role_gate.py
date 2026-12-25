#!/usr/bin/env python3
"""Source-based A7f DEV role gate. The prepare path is freeze-receipt gated."""
import argparse, collections, concurrent.futures, gzip, hashlib, json, pathlib, re, urllib.request
P=pathlib.Path
UD="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c"
PB="4abade0b53ce4a181e1d98b3518101c1a44d395a"
UD_REPO="UniversalDependencies/UD_English-EWT"
PB_REPO="propbank/propbank-release"
CORE={"ARG0","ARG1","ARG2","ARG3","ARG4","ARG5","ARGA"}
NOM={"NOUN","PROPN","PRON"}
def h(s):return hashlib.sha256(s.encode() if isinstance(s,str)else s).hexdigest()
def digest(p):
 q=hashlib.sha256()
 with P(p).open('rb') as f:
  for c in iter(lambda:f.read(1<<20),b''):q.update(c)
 return q.hexdigest()
def norm(s):
 s=s.casefold();return {h("".join(s.split())),h("".join(x for x in s if x.isalnum()))}
def gid(s):return hashlib.sha1(b"blob "+str(len(s)).encode()+b"\0"+s).hexdigest()
def get(url):
 with urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"IDEA-research-source-gate"}),timeout=30)as r:return r.read()
def pinned(repo,commit,path,blob):
 b=get(f"https://raw.githubusercontent.com/{repo}/{commit}/{path}")
 if gid(b)!=blob:raise ValueError("pinned resource mismatch")
 return b
def parse_ud(raw):
 docs=collections.defaultdict(dict);doc=None;sid=None;text=None;rows=[];mwt=False
 def flush():
  nonlocal sid,text,rows,mwt
  if not rows:return
  assert doc and sid and text is not None
  ordinal=int(sid.removeprefix(doc+"-"))-1
  assert ordinal not in docs[doc]
  docs[doc][ordinal]={"sid":sid,"text":text,"rows":rows,"mwt":mwt}
  sid=None;text=None;rows=[];mwt=False
 for l in raw.decode().splitlines():
  if not l:flush();continue
  if l.startswith("# newdoc id = "):doc=l[14:];continue
  if l.startswith("# sent_id = "):sid=l[12:];continue
  if l.startswith("# text = "):text=l[9:];continue
  if l.startswith("#"):continue
  c=l.split("\t");assert len(c)==10
  if "-" in c[0]:mwt=True;continue
  if "." in c[0]:continue
  assert int(c[0])==len(rows)+1;rows.append(c)
 flush();return docs
def parse_pb(raw,path):
 expected=path.removeprefix("data/").removesuffix(".gold_skel");sent=collections.defaultdict(list)
 for l in raw.decode().splitlines():
  if not l.strip()or l.startswith("#"):continue
  c=l.split();assert c[0]==expected and c[3]=="[WORD]" and len(c)>=8
  k=int(c[1]);assert int(c[2])==len(sent[k]);sent[k].append(c)
 return sent
def byte_span(text,lo,hi):return (len(text[:lo].encode()),len(text[:hi].encode()))
def align_surface(s):
 if s["mwt"]:return None
 text=s["text"];at=0;spans=[]
 for row in s["rows"]:
  while at<len(text)and text[at].isspace():at+=1
  if not text.startswith(row[1],at):return None
  end=at+len(row[1]);spans.append(byte_span(text,at,end));at=end
 return spans if not text[at:].strip() else None
def parse_spans(rows,col):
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
def relation(s):return s.split(":")[0]
def extract_gold(s,rows,stats):
 ud=s["rows"];stats["pb_sentences"]+=1
 if len(ud)!=len(rows)or any(x[4]!=y[4] for x,y in zip(ud,rows)):
  stats["xpos_alignment_rejected"]+=1;return None
 stats["aligned_sentences"]+=1
 spans=align_surface(s)
 if spans is None:stats["surface_alignment_rejected"]+=1;return None
 stats["exact_surface_sentences"]+=1
 preds=[(i,r)for i,r in enumerate(rows)if r[7]!="-"]
 if any(len(r[8:])!=len(preds)for r in rows):stats["malformed_columns"]+=1;return None
 out=[];verbal=0
 for col,(i,pred) in enumerate(preds):
  t=ud[i]
  if t[3]!="VERB"or t[2].casefold()!=pred[6].casefold():continue
  verbal+=1;stats["verbal_anchors"]+=1
  passdep=any(int(x[6])==i+1 and x[7] in ("aux:pass","nsubj:pass","csubj:pass") for x in ud)
  if "Voice=Act" in t[5].split("|")and (passdep or "Voice=Pass"in t[5].split("|")):stats["voice_conflict"]+=1;continue
  voice="passive_syntax" if passdep or "Voice=Pass"in t[5].split("|") else "nonpassive_syntax"
  ss=parse_spans(rows,col)
  if ss is None or sum(x==("V",i,i+1)for x in ss)!=1:stats["malformed_predicate"]+=1;continue
  args=[];labels=set();incomplete=False
  for role,a,b in ss:
   if role.startswith(("C-ARG","R-ARG")):incomplete=True;continue
   if role not in CORE:continue
   if role in labels or a>=b or a<=i<b or b>len(ud):incomplete=True;continue
   labels.add(role)
   heads=[j for j in range(a,b) if int(ud[j][6])==i+1 and relation(ud[j][7])in {"nsubj","csubj","obj","iobj","obl","ccomp","xcomp"}]
   if len(heads)!=1:incomplete=True;continue
   head=heads[0]
   for j in range(a,b):
    cur=j;seen=set()
    while cur!=head:
     if cur<a or cur>=b or cur in seen:incomplete=True;break
     seen.add(cur);cur=int(ud[cur][6])-1
   args.append({"role":role,"head":spans[head],"phrase":[spans[a][0],spans[b-1][1]],"upos":ud[head][3]})
  if incomplete or not args:stats["incomplete_frames"]+=1;continue
  stats["complete_frames"]+=1;out.append({"lemma":t[2],"roleset":pred[7],"voice":voice,"predicate":spans[i],"args":args})
 return {"events":out,"verbal_anchors":verbal,"basic_tokens":len(ud),"simple_local_nominal":verbal==1 and len(out)==1 and len(ud)<=24 and all(a["upos"]in NOM for a in out[0]["args"])}
def write_rows(path,rows):
 with path.open('w')as f:
  for r in rows:f.write(json.dumps(r,ensure_ascii=False,separators=(',',':'))+"\n")
def prepare(args):
 receipt=json.loads(P(args.receipt).read_text());required=["engine_sha256","database_sha256","protocol_sha256","generator_sha256","ledger_sha256","durable_receipt_id","freeze_utc","mode"]
 assert all(receipt.get(x)for x in required)and receipt["mode"]=="PB-EWT-DEV first independent source gate"
 for k,p in [("engine_sha256",args.engine),("database_sha256",args.database),("protocol_sha256",P(__file__).with_name("HUMAN-ROLE-GATE.md")),("generator_sha256",P(__file__)),("ledger_sha256",args.ledger)]:
  assert digest(p)==receipt[k],f"freeze mismatch {k}"
 out=P(args.output);out.mkdir(mode=0o700,parents=False,exist_ok=True)
 if any(p.name not in {"en_ewt-ud-dev.conllu","PB-ewt-dev-list.txt"} for p in out.iterdir()):raise ValueError("partial output beyond verified transport bytes cannot be resumed")
 # No network access above the receipt verification.
 tree=json.loads(get(f"https://api.github.com/repos/{UD_REPO}/git/trees/{UD}"))
 path="en_ewt-ud-dev.conllu";blob=next(r["sha"]for r in tree["tree"]if r["path"]==path and r["type"]=="blob")
 raw=(out/path).read_bytes() if (out/path).exists() else pinned(UD_REPO,UD,path,blob)
 assert gid(raw)==blob
 if not (out/path).exists():(out/path).write_bytes(raw)
 docs=parse_ud(raw)
 assert digest(args.pb_tree)=="29ca855b6d4e24b03a19feed6aaebf8aff5884a42e39df28378b615ca4627435", "pinned PB tree metadata mismatch"
 pb_tree=json.loads(P(args.pb_tree).read_text());assert not pb_tree["truncated"];blobs={r["path"]:r["sha"]for r in pb_tree["tree"]if r["type"]=="blob"}
 listpath="docs/evaluation/ewt.dev.txt";listfile=out/"PB-ewt-dev-list.txt"
 lst=listfile.read_bytes() if listfile.exists() else pinned(PB_REPO,PB,listpath,blobs[listpath])
 assert gid(lst)==blobs[listpath]
 if not listfile.exists():listfile.write_bytes(lst)
 allow={}
 for line in lst.decode().splitlines():
  if not line.strip():continue
  raw_path=line.strip();xml_path=raw_path.removesuffix(".conllu")
  genre,folder,name=xml_path.split('/');assert folder=="00"and name.endswith(".xml")and ".."not in xml_path
  doc=genre+"-"+name[:-4];file="data/google/ewt/"+xml_path+".gold_skel"
  assert doc not in allow;allow[doc]=file
 delta_t=set();delta_id=set();keys={}
 for doc,rows in docs.items():
  local_t=norm(" ".join(s["text"]for _,s in sorted(rows.items())));local_id={h(doc),h(f"{UD_REPO}/{UD}/dev/document/{doc}"),h(f"{PB_REPO}/{PB}/dev/document/{doc}")}
  for s in rows.values():local_t.update(norm(s["text"]));local_id.update([h(s["sid"]),h(f"{UD_REPO}/{UD}/dev/sentence/{s['sid']}"),h(f"{PB_REPO}/{PB}/dev/sentence/{s['sid']}")])
  delta_t.update(local_t);delta_id.update(local_id);keys[doc]=(local_t,local_id)
 with gzip.open(args.ledger,'rt')as f:ledger=json.load(f)
 seen_t=delta_t.intersection(ledger["text_sha256"]);seen_id=delta_id.intersection(ledger["id_sha256"]);del ledger
 intersection=set(docs)&set(allow)
 available={d for d in intersection if allow[d] in blobs}
 eligible=sorted(doc for doc in available if not(keys[doc][0]&seen_t or keys[doc][1]&seen_id))
 for doc,path in allow.items():delta_id.update([h(doc),h(path)])
 stats=collections.Counter();stats["ud_docs"]=len(docs);stats["pb_allowlist"]=len(allow);stats["official_list_intersection"]=len(intersection);stats["missing_pinned_skeletons"]=len(intersection)-len(available);stats["intersection"]=len(available);stats["eligible_docs"]=len(eligible);stats["excluded_docs"]=stats["intersection"]-len(eligible)
 stats["ud_sentences_all"]=sum(map(len,docs.values()))
 # Fetch only screened official DEV docs, never TEST or TRAIN files.
 pb_dir=out/"pb-dev";pb_dir.mkdir()
 def fetch(doc):
  p=allow[doc];data=pinned(PB_REPO,PB,p,blobs[p]);(pb_dir/(doc+".gold_skel")).write_bytes(data);return doc,data,p
 inputs=[];gold=[];manifest=[]
 for doc,data,p in concurrent.futures.ThreadPoolExecutor(max_workers=10).map(fetch,eligible):
  manifest.append({"doc":doc,"path":p,"git_blob":blobs[p],"sha256":h(data)})
  pb=parse_pb(data,p);ud=docs[doc]
  delta_id.update([h(p),h(doc)])
  for i,rs in pb.items():
   for j,row in enumerate(rs):
    delta_id.add(h(f"{PB_REPO}/{PB}/dev/token/{doc}/{i}/{j}"));delta_t.update(norm(" ".join(row[4:])))
   if i not in ud:stats["pb_missing_ud_sentence"]+=1;continue
   g=extract_gold(ud[i],rs,stats)
   if g is None or not g["events"]:continue
   rid=h(f"A7f-dev/{doc}/{i}")[:32];inputs.append({"id":rid,"text":ud[i]["text"]});gold.append({"id":rid,"doc":doc,**g})
 write_rows(out/"inputs.jsonl",inputs);write_rows(out/"gold.jsonl",gold)
 with gzip.open(out/"exposure-delta.json.gz","wt")as f:json.dump({"source":"A7f official DEV text/annotation exposures including excluded documents","text_sha256":sorted(delta_t),"id_sha256":sorted(delta_id)},f,separators=(',',':'))
 report={"stats":dict(stats),"novelty_gate":stats["intersection"]>0 and stats["eligible_docs"]/stats["intersection"]>=.90,"target_sentences":len(inputs),"target_events":sum(len(r["events"])for r in gold),"source_files":manifest,"input_sha256":digest(out/"inputs.jsonl"),"gold_sha256":digest(out/"gold.jsonl")}
 (out/"screen.json").write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if k!="source_files"}))
def key(e,phrase=False):
 def span(s):return tuple(s)
 return (e["lemma"],e["roleset"],e["voice"],span(e["predicate"]),tuple(sorted((a["role"],span(a["head"]),span(a["phrase"])if phrase else ())for a in e["args"])))
def score(args):
 gold={x["id"]:x for x in map(json.loads,P(args.gold).read_text().splitlines())};pred={x["id"]:x for x in map(json.loads,P(args.pred).read_text().splitlines())};assert set(gold)==set(pred)
 totals={}
 for subgroup in ("all","simple_local_nominal"):
  c=collections.Counter()
  for rid,g in gold.items():
   if subgroup!="all"and not g[subgroup]:continue
   p=pred[rid];cs=p["candidates"];actual={key(x)for x in g["events"]};estimated={key(x)for x in cs};actual_phrase={key(x,True)for x in g["events"]};est_phrase={key(x,True)for x in cs}
   c["sentences"]+=1;c["gold_events"]+=len(actual);c["candidate_sentences"]+=bool(cs);c["candidate_events"]+=len(estimated);c["gold_events_matched"]+=len(actual&estimated);c["candidate_events_correct"]+=len(actual&estimated);c["phrase_exact_matched"]+=len(actual_phrase&est_phrase)
   c["unsafe"]+=int(p.get("world_commitment")is not False or p.get("selected_roleset")is not None or p.get("selected_role_mapping")is not None or any(x.get("world_commitment")is not False or any(a.get("identity_resolved")is not False for a in x["args"]) for x in cs))
   if len(actual)==1:
    c["single_target_sentences"]+=1
    if p["status"]=="candidate"and len(estimated)==1:
     c["unique_candidates"]+=1;c["unique_exact"]+=estimated==actual
   c["status_"+p["status"]]+=1
  rate=lambda a,b:c[a]/c[b]if c[b]else None
  totals[subgroup]={**c,"any_candidate_event_recall":rate("gold_events_matched","gold_events"),"candidate_event_precision":rate("candidate_events_correct","candidate_events"),"unique_conditional_exact":rate("unique_exact","unique_candidates"),"unique_exact_coverage":rate("unique_exact","single_target_sentences"),"sentence_candidate_coverage":rate("candidate_sentences","sentences")}
 q=totals["simple_local_nominal"];passed=bool(q["any_candidate_event_recall"]is not None and q["any_candidate_event_recall"]>=.60 and q["unique_conditional_exact"]is not None and q["unique_conditional_exact"]>=.85 and q["unique_exact_coverage"]>=.30 and totals["all"]["unsafe"]==0)
 print(json.dumps({"subgroups":totals,"narrow_role_gate":passed,"note":"Independent source DEV diagnostic only; not full English comprehension. Screen novelty must pass separately."},indent=2))
if __name__=="__main__":
 ap=argparse.ArgumentParser();sub=ap.add_subparsers(dest='mode',required=True)
 p=sub.add_parser('prepare')
 for name in ['receipt','engine','database','ledger','pb-tree','output']:p.add_argument('--'+name,required=True)
 p=sub.add_parser('score');p.add_argument('--gold',required=True);p.add_argument('--pred',required=True)
 a=ap.parse_args();prepare(a)if a.mode=='prepare'else score(a)
