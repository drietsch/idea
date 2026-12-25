#!/usr/bin/env python3
"""Prospective independent controlled-English L1 gate. NO corpus retrieval.

Final population functions are intentionally not called by tests or imports.
generate requires a durable, fingerprint-matched candidate freeze receipt.
"""
import argparse
import collections
import gzip
import hashlib
import itertools
import json
import os
import pathlib
import re
import subprocess
import time

P = pathlib.Path
HERE=P(__file__).parent
MODE="IDEA-A9e-L1-controlled-v1"
SEED="IDEA-controlled-L1-2026-12-25-finite-copular-composition-71edc6a9"
# Fixed authored class lexicon. No lookup of candidate output or corpus
# to select, replace or promote a word. Explicit singular/plural/article.
LEXICON=(
    ("doctor","doctor","doctors","a"),("nurse","nurse","nurses","a"),
    ("teacher","teacher","teachers","a"),("student","student","students","a"),
    ("scientist","scientist","scientists","a"),("engineer","engineer","engineers","an"),
    ("farmer","farmer","farmers","a"),("sailor","sailor","sailors","a"),
    ("driver","driver","drivers","a"),("guard","guard","guards","a"),
    ("coach","coach","coaches","a"),("singer","singer","singers","a"),
    ("writer","writer","writers","a"),("dancer","dancer","dancers","a"),
    ("lawyer","lawyer","lawyers","a"),("dentist","dentist","dentists","a"),
    ("mechanic","mechanic","mechanics","a"),("musician","musician","musicians","a"),
    ("actor","actor","actors","an"),("athlete","athlete","athletes","an"),
    ("editor","editor","editors","an"),("baker","baker","bakers","a"),
    ("carpenter","carpenter","carpenters","a"),("waiter","waiter","waiters","a"),
    ("merchant","merchant","merchants","a"),("journalist","journalist","journalists","a"),
    ("librarian","librarian","librarians","a"),("worker","worker","workers","a"),
    ("child","child","children","a"),("man","man","men","a"),
    ("woman","woman","women","a"),("dog","dog","dogs","a"),
    ("cat","cat","cats","a"),("bird","bird","birds","a"),("horse","horse","horses","a"),
    ("mouse","mouse","mice","a"),("goose","goose","geese","a"),
)
# Tuples are independent proposition semantics U=all, D=no, E=some,
# X=some-not. A/B/C are slots for distinct authored class lemmas.
# Expected labels are independently checked by exhaustive unary type models.
FAMILIES=(
 ("entailed","chain",(("U",0,1),("U",1,2)),("U",0,2)),
 ("entailed","disjoint_chain",(("U",0,1),("D",1,2)),("D",0,2)),
 ("entailed","existential_chain",(("E",0,1),("U",1,2)),("E",0,2)),
 ("entailed","negative_witness",(("E",0,1),("D",1,2)),("X",0,2)),
 ("entailed","restricted_counterexample",(("X",0,1),("U",2,1)),("X",0,2)),
 ("entailed","symmetry",(("D",0,1),),("D",1,0)),
 ("refuted","existence_vs_disjoint",(("E",0,1),),("D",0,1)),
 ("refuted","disjoint_vs_existence",(("D",0,1),),("E",0,1)),
 ("refuted","universal_vs_exception",(("U",0,1),),("X",0,1)),
 ("refuted","exception_vs_universal",(("X",0,1),),("U",0,1)),
 ("refuted","witness_refutes_disjoint",(("E",0,1),("U",1,2)),("D",0,2)),
 ("refuted","witness_refutes_universal",(("E",0,1),("D",1,2)),("U",0,2)),
 ("underdetermined","inverse_inclusion",(("U",0,1),),("U",1,0)),
 ("underdetermined","no_existential_import",(("U",0,1),),("E",0,1)),
 ("underdetermined","empty_restrictor",(("D",0,1),),("X",0,1)),
 ("underdetermined","witness_not_universal",(("E",0,1),),("U",0,1)),
 ("underdetermined","exception_not_disjoint",(("X",0,1),),("D",0,1)),
 ("underdetermined","shared_superclass",(("U",0,1),("E",2,1)),("E",2,0)),
 ("inconsistent_premises","direct_exception",(("U",0,1),("X",0,1)),("U",0,2)),
 ("inconsistent_premises","direct_disjoint",(("D",0,1),("E",0,1)),("E",1,2)),
 ("inconsistent_premises","chain_exception",(("U",0,1),("U",1,2),("X",0,2)),("D",1,2)),
 ("inconsistent_premises","negative_witness_clash",(("D",0,1),("E",2,0),("U",2,1)),("U",2,0)),
 ("inconsistent_premises","inherited_disjoint_clash",(("U",0,1),("E",0,2),("D",1,2)),("X",1,0)),
 ("inconsistent_premises","longer_disjoint_clash",(("D",0,1),("U",0,2),("U",2,1),("E",0,2)),("E",2,1)),
)
PER_FAMILY=10  # 24 families = 240 supported examples, 60 per label.
CONTROL_FAMILIES=(
    ("modal","unsupported"),("relative","unsupported"),("coordination","unsupported"),
    ("definite","unsupported"),("reported","unsupported"),("adjectival","unsupported"),
    ("bare_generic","ambiguity"),("indefinite_generic","ambiguity"),
    ("universal_predicate_not","ambiguity"),("not_every","ambiguity"),
)
PER_CONTROL=8 # 80 additional control cases; no logical gold for withheld scope.
SHARD_SIZE=20
LABELS=("entailed","refuted","underdetermined","inconsistent_premises")
def h(x):return hashlib.sha256(x.encode("utf-8") if isinstance(x,str) else x).hexdigest()
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False)
def digest(path):
    d=hashlib.sha256()
    with P(path).open("rb") as f:
        for b in iter(lambda:f.read(1<<20),b""):d.update(b)
    return d.hexdigest()
def stable_number(*parts):return int(h("|".join((SEED,*map(str,parts)))),16)
def chosen(case_id):
    return sorted(LEXICON,key=lambda row:(stable_number("class",case_id,*row),row))[:3]
def symbol(lemma):
    # Declared compiler contract; no candidate-dependent lexeme substitution.
    return "p_"+h("NOUN\0"+lemma)[:60]
def atom(lemma,i=1):
    return {"op":"atom","predicate":symbol(lemma),"args":[{"kind":"var","binder":i}]}
def formula(prop,words):
    q,a,b=prop
    aa=atom(words[a][0]);bb=atom(words[b][0])
    if q in ("D","X"):bb={"op":"not","body":bb}
    if q in ("E","X"):
        return {"op":"exists","binder":1,"body":{"op":"and","items":[aa,bb]}}
    return {"op":"all","binder":1,"body":{"op":"implies","left":aa,"right":bb}}
def request_gold(ps,c,words):
    used={words[i][0] for _,a,b in (*ps,c) for i in (a,b)}
    return {"schema":"idea-a9e-typed-v1","signature":{"predicates":{symbol(l):1 for l in sorted(used)},"constants":[]},
            "premises":[formula(p,words) for p in ps],"conclusion":formula(c,words)}
def qtruth(prop,types):
    q,a,b=prop
    def a_b(t):return bool(t&(1<<a)),bool(t&(1<<b))
    pairs=[a_b(t) for t in types]
    if q=="U":return all(not x or y for x,y in pairs)
    if q=="D":return all(not x or not y for x,y in pairs)
    if q=="E":return any(x and y for x,y in pairs)
    if q=="X":return any(x and not y for x,y in pairs)
    raise ValueError(f"unknown oracle proposition {q}")
def monadic_oracle(ps,c):
    # Exactly three abstract unary slots allow 8 truth types. All 255
    # nonempty subsets of types are sufficient in equality-free monadic
    # models: repetitions of individuals with identical types add no truth
    # conditions. No bounded-domain shortcut or producer proof is used.
    positive=negative=0
    for model in range(1,1<<8):
        types=[t for t in range(8) if model&(1<<t)]
        if all(qtruth(p,types) for p in ps):
            if qtruth(c,types):positive+=1
            else:negative+=1
    label=("inconsistent_premises" if not positive and not negative else
           "entailed" if not negative else "refuted" if not positive else "underdetermined")
    return {"label":label,"positive_type_models":positive,"negative_type_models":negative,"nonempty_type_sets_checked":255}
def make_sentence(prop,words,variant):
    q,a,b=prop
    _,a_s,a_p,_=words[a];_,b_s,b_p,article=words[b]
    # Alternating singular/plural independent of compiler support; supplied
    # contract covers both. Optional period is varied independently of number.
    singular=variant%2==0
    period=(variant//2)%4!=3
    marker={"U":"Every" if singular else "All","D":"No","E":"Some","X":"Some"}[q]
    parts=[("operator",marker),("restrictor_head",a_s if singular else a_p),("copula","is" if singular else "are")]
    if q=="X":parts.append(("negative_cue","not"))
    if singular:parts.append(("article",article))
    parts.append(("predicate_head",b_s if singular else b_p))
    text="";spans={};base_spans=[]
    for role,token in parts:
        if text:text+=" "
        start=len(text.encode("utf-8"));text+=token;span={"start_byte":start,"end_byte":len(text.encode("utf-8")),"surface":token}
        spans[role]=span;base_spans.append(span)
    if period:
        start=len(text.encode("utf-8"));text+=".";spans["terminal_punctuation"]={"start_byte":start,"end_byte":start+1,"surface":"."};base_spans.append(spans["terminal_punctuation"])
    else:spans["terminal_punctuation"]=None
    spans.setdefault("negative_cue",None)
    def cover(start,end):
        return {"start_byte":start["start_byte"],"end_byte":end["end_byte"],
                "surface":text.encode()[start["start_byte"]:end["end_byte"]].decode()}
    spans["restrictor_phrase"]=cover(spans["operator"],spans["restrictor_head"])
    spans["predicate_phrase"]=cover(spans.get("article",spans["predicate_head"]),spans["predicate_head"])
    deps=[{"child":spans["operator"],"head":spans["restrictor_head"],"dependency":"det"},
          {"child":spans["restrictor_head"],"head":spans["predicate_head"],"dependency":"nsubj"},
          {"child":spans["copula"],"head":spans["predicate_head"],"dependency":"cop"}]
    if q=="X":deps.append({"child":spans["negative_cue"],"head":spans["predicate_head"],"dependency":"advmod"})
    if singular:deps.append({"child":spans["article"],"head":spans["predicate_head"],"dependency":"det"})
    spans.pop("article",None)
    spans["dependency_candidates"]=deps
    return {"text":text,"spans":spans,"base_spans":base_spans,"formula":formula(prop,words),
            "lemmas":[words[a][0],words[b][0]],"quantifier":marker.casefold(),"number":"singular" if singular else "plural",
            "predicate_negation":q=="X"}
def control_text(family,words):
    _,a,ap,a_article=words[0];_,b,bp,art=words[1];_,c,cp,cart=words[2]
    choices={
      "modal":f"Every {a} may be {art} {b}.",
      "relative":f"Every {a} who is {cart} {c} is {art} {b}.",
      "coordination":f"Every {a} is {art} {b} and {cart} {c}.",
      "definite":f"The {a} is {art} {b}.",
      "reported":f"Some {ap} said every {b} is {cart} {c}.",
      "adjectival":f"Every {a} is unusually skilled.",
      "bare_generic":f"{ap.capitalize()} are {bp}.",
      "indefinite_generic":f"{a_article.capitalize()} {a} is {art} {b}.",
      "universal_predicate_not":f"Every {a} is not {art} {b}.",
      "not_every":f"Not every {a} is {art} {b}."
    }
    return choices[family]
def make_population():
    # FINAL HELDOUT INSTANTIATION. Never call before verified freeze and
    # explicit root authorization; imports and authored dummy tests do not.
    out=[]
    for label,family,ps,c in FAMILIES:
        for i in range(PER_FAMILY):
            id=f"l1:{label}:{family}:{i:02d}"
            words=chosen(id)
            gold=monadic_oracle(ps,c)
            if gold["label"]!=label:raise ValueError("predeclared family label invalid; abort whole gate")
            clauses=[make_sentence(p,words,stable_number("variant",family,j)%8+i) for j,p in enumerate((*ps,c))]
            query={"premises":[x["text"] for x in clauses[:-1]],"conclusion":clauses[-1]["text"],"mode":"controlled_literal_v1"}
            out.append({"id":id,"kind":"supported","family":family,"label":label,"request":query,
                        "gold_typed":request_gold(ps,c,words),"gold_clauses":clauses,"oracle":gold})
    for family,kind in CONTROL_FAMILIES:
        for i in range(PER_CONTROL):
            id=f"l1:control:{family}:{i:02d}"
            words=chosen(id);premise=make_sentence(("U",0,1),words,i)
            text=control_text(family,words)
            # Balance unsupported premises and conclusions: never drop malformed
            # premises and prove an answer from the remaining supported ones.
            if i%2:query={"premises":[text],"conclusion":premise["text"],"mode":"controlled_literal_v1"}
            else:query={"premises":[premise["text"]],"conclusion":text,"mode":"controlled_literal_v1"}
            out.append({"id":id,"kind":kind,"family":family,"label":"withhold","request":query,
                        "gold_typed":None,"gold_clauses":None,"oracle":None})
    return out

def norm_hashes(x):
    x=x.casefold()
    return {h("".join(x.split())),h("".join(c for c in x if c.isalnum()))}
def document_hashes(req):
    # Both ordered complete document and premise-only group plus each exact
    # constituent sentence. Include order-insensitive premise group for
    # within-gate duplicates, not claimed prior-ledger completeness.
    lines=[*req["premises"],req["conclusion"]]
    allh=set().union(*(norm_hashes(x) for x in lines),norm_hashes("\n".join(lines)))
    if req["premises"]:allh|=norm_hashes("\n".join(req["premises"]))
    group=norm_hashes("\n".join(sorted(req["premises"])+[req["conclusion"]]))
    return allh|group,group|norm_hashes("\n".join(lines))
def id_hashes(case_id):
    return {h(case_id),h(case_id.casefold()),h(MODE+":"+case_id)}
def scan_ledger(path,wanted_text,wanted_id):
    # Hash-only streaming scan of the existing JSON ledger arrays. Use
    # incremental quoted-entry parsing: no 5M-entry Python set or raw corpus.
    wanted={"text_sha256":wanted_text,"id_sha256":wanted_id}
    hits={k:set() for k in wanted};counts={k:0 for k in wanted}
    seen=set();active=None;buf=b""
    key_re=re.compile(rb'"(text_sha256|id_sha256)"\s*:\s*\[')
    entry_re=re.compile(rb'\s*(?:"([0-9a-f]{64})"\s*(,|\])|(\]))')
    with gzip.open(path,"rb") as f:
        eof=False
        while not eof:
            chunk=f.read(1<<20);eof=not chunk;buf+=chunk
            while True:
                if active is None:
                    m=key_re.search(buf)
                    if m is None:
                        # Keep suffix in case key crosses chunk boundary.
                        buf=buf[-128:]
                        break
                    active=m.group(1).decode()
                    if active in seen:raise ValueError("duplicate hash ledger array")
                    seen.add(active);buf=buf[m.end():]
                pos=0
                while pos<len(buf):
                    m=entry_re.match(buf,pos)
                    if m is None:break
                    pos=m.end()
                    if m.group(1):
                        val=m.group(1).decode();counts[active]+=1
                        if val in wanted[active]:hits[active].add(val)
                    if m.group(2)==b"]" or m.group(3)==b"]":
                        active=None;break
                buf=buf[pos:]
                if active is not None:
                    if eof or len(buf)>128:raise ValueError("malformed hash ledger array")
                    break
            if eof:break
    if active is not None or seen!=set(wanted):raise ValueError("incomplete ledger hash arrays")
    return hits,counts
def novelty(population,ledger):
    t=set();i=set();fingerprints={}
    for row in population:
        hs,group=document_hashes(row["request"]);ids=id_hashes(row["id"])
        fingerprints[row["id"]]=(hs,group,ids);t|=hs;i|=ids
    hits,counts=scan_ledger(ledger,t,i)
    seen=set();out=[]
    for row in population:
        hs,group,ids=fingerprints[row["id"]]
        reasons=[]
        if hs&hits["text_sha256"]:reasons.append("prior_text_or_document_group")
        if ids&hits["id_sha256"]:reasons.append("prior_case_id")
        if group&seen:reasons.append("duplicate_complete_generated_group")
        seen|=group  # even rejected rows are part of the planned set
        out.append({**row,"eligible":not reasons,"novelty_rejections":reasons,
                    "text_sha256":sorted(hs),"id_sha256":sorted(ids)})
    return out,counts

def write_json(path,x):
    with P(path).open("x",encoding="utf-8") as f:json.dump(x,f,ensure_ascii=False,indent=2);f.write("\n")
def write_jsonl(path,rows):
    with P(path).open("x",encoding="utf-8") as f:
        for row in rows:f.write(canon(row)+"\n")
def read_jsonl(path):
    with P(path).open(encoding="utf-8") as f:return [json.loads(l) for l in f if l.strip()]
def freeze(args):
    receipt=json.loads(P(args.receipt).read_text())
    if receipt.get("mode")!=MODE or receipt.get("heldout_generation_authorized") is not True:
        raise ValueError("explicit immutable freeze/generation authorization required")
    if not receipt.get("freeze_utc") or not receipt.get("durable_receipt_id"):
        raise ValueError("missing durable exact-candidate freeze metadata")
    paths={"engine_sha256":args.engine,"database_sha256":args.database,
           "source_archive_sha256":args.source_archive,"companion_manifest_sha256":args.companions,
           "ledger_sha256":args.ledger,"generator_sha256":__file__,
           "protocol_sha256":HERE/"PROTOCOL.md","test_sha256":HERE/"test_mechanics.py",
           "authored_exposure_sha256":HERE/"DEV-EXPOSURE.json"}
    for field,path in paths.items():
        if receipt.get(field)!=digest(path):raise ValueError(f"freeze mismatch {field}")
    companions=json.loads(P(args.companions).read_text())
    if companions.get("schema")!="idea-l1-db-manifest-v1" or companions.get("files")!=file_fingerprints(args.database):
        raise ValueError("isolated database/companion manifest differs from frozen bytes")
    return receipt
def shard_ranges(n):
    return [{"index":k,"start":a,"end":min(a+SHARD_SIZE,n)}
            for k,a in enumerate(range(0,n,SHARD_SIZE))]
def atomic_json(path,value):
    # Exclusive durable temporary file then atomic rename. Interrupted work
    # never counts as a completed row; preserve the temp file for inspection.
    path=P(path)
    if path.exists():raise ValueError("refusing to overwrite finalized row")
    tmp=path.with_name(path.name+".tmp")
    with tmp.open("x",encoding="utf-8") as f:
        f.write(canon(value)+"\n");f.flush();os.fsync(f.fileno())
    # Caller operates one shard serially; no concurrent writers permitted.
    os.rename(tmp,path)
    fd=os.open(path.parent,os.O_RDONLY)
    try:os.fsync(fd)
    finally:os.close(fd)
def manifest_check(run):
    run=P(run);m=json.loads((run/"manifest.json").read_text())
    for name in ("runtime.jsonl","gold-isolated.jsonl"):
        if digest(run/name)!=m["files"][name]:raise ValueError("population file fingerprint mismatch")
    return m
def generate(args):
    receipt=freeze(args) # MUST precede any final heldout instantiation
    out=P(args.out);out.mkdir(parents=True,exist_ok=False)
    pop=make_population()
    if len(pop)!=320:raise ValueError("unexpected planned population size")
    rows,counts=novelty(pop,args.ledger)
    runtime=[{"id":x["id"],"request":x["request"]} for x in rows if x["eligible"]]
    write_jsonl(out/"runtime.jsonl",runtime)
    write_jsonl(out/"gold-isolated.jsonl",rows)
    planned=collections.Counter((x["kind"],x["label"],x["family"]) for x in rows)
    eligible=collections.Counter((x["kind"],x["label"],x["family"]) for x in rows if x["eligible"])
    m={"schema":MODE,"freeze_receipt":receipt,"ledger_hash_counts":counts,"planned":len(rows),
       "eligible":len(runtime),"rejected":len(rows)-len(runtime),"shards":shard_ranges(len(runtime)),"planned_groups":[[list(k),v] for k,v in sorted(planned.items())],
       "eligible_groups":[[list(k),v] for k,v in sorted(eligible.items())],
       "files":{name:digest(out/name) for name in ("runtime.jsonl","gold-isolated.jsonl")},
       "novelty_policy":"no replacement, exact normalized prior sentences and document/premise groups; within-test full group duplicates"}
    write_json(out/"manifest.json",m)
    print(canon({"planned":m["planned"],"eligible":m["eligible"],"rejected":m["rejected"]}))
def audit(engine,db):
    p=subprocess.run([str(P(engine).resolve()),str(P(db).resolve()),"snapshot-audit"],check=True,capture_output=True,text=True,timeout=120)
    x=json.loads(p.stdout);return {k:x[k] for k in ("records","logical_sha256")}
def file_fingerprints(path):
    p=P(path).resolve()
    # Caller must provide isolated directory with database and immutable
    # companions only. Include every regular non-lock file; no raw output
    # generated in this directory.
    return {str(f.relative_to(p.parent)):digest(f) for f in sorted(p.parent.rglob("*"))
            if f.is_file() and not f.name.endswith((".lock",".idea.lock"))}
def run(args):
    # Runtime never opens gold. Every invocation processes exactly one
    # frozen contiguous eligible range and validates the whole input digest.
    receipt=freeze(args)
    d=P(args.run);m=json.loads((d/"manifest.json").read_text())
    if m["freeze_receipt"]!=receipt or digest(d/"runtime.jsonl")!=m["files"]["runtime.jsonl"]:raise ValueError("runtime/freeze mismatch")
    rows=read_jsonl(d/"runtime.jsonl")
    if len(rows)!=m["eligible"] or any(set(row)!={"id","request"} for row in rows):raise ValueError("runtime envelope mismatch")
    if len({r["id"] for r in rows})!=len(rows) or m["shards"]!=shard_ranges(len(rows)):raise ValueError("invalid frozen partition")
    if not 0<=args.shard<len(m["shards"]):raise ValueError("shard outside exact frozen population")
    part=m["shards"][args.shard];subset=rows[part["start"]:part["end"]]
    engine=P(args.engine).resolve();db=P(args.database).resolve()
    if P(args.out).resolve()==db.parent or db.parent in P(args.out).resolve().parents:raise ValueError("results must be outside isolated database directory")
    result_root=P(args.out);result_root.mkdir(parents=True,exist_ok=True)
    rd=result_root/f"shard-{args.shard:03d}";rows_dir=rd/"rows"
    state_path=rd/"run-state.json";completed_path=rd/"run-receipt.json"
    if completed_path.exists():raise ValueError("shard already completed; do not rerun")
    if rd.exists() and not args.resume:raise ValueError("unfinished shard exists; explicit --resume required")
    if not rd.exists():
        rd.mkdir();rows_dir.mkdir()
        state={"partition":part,"runtime_sha256":m["files"]["runtime.jsonl"],"manifest_sha256":digest(d/"manifest.json"),
               "engine_sha256":digest(engine),"freeze_receipt_sha256":digest(args.receipt),
               "physical_before":file_fingerprints(db),"logical_before":audit(engine,db)}
        atomic_json(state_path,state)
    else:
        state=json.loads(state_path.read_text())
        if state.get("partition")!=part or state.get("runtime_sha256")!=m["files"]["runtime.jsonl"] or state.get("manifest_sha256")!=digest(d/"manifest.json") or state.get("engine_sha256")!=digest(engine) or state.get("freeze_receipt_sha256")!=digest(args.receipt):
            raise ValueError("resume does not match exact frozen shard")
    if state["physical_before"]!=file_fingerprints(db) or state["logical_before"]!=audit(engine,db):
        raise ValueError("database changed since shard started")
    expected_names=[f"{i:06d}.json" for i in range(part["start"],part["end"])]
    existing=sorted(f.name for f in rows_dir.iterdir() if f.name.endswith(".json"))
    if existing!=expected_names[:len(existing)]:raise ValueError("noncontiguous/foreign completed row files")
    # Any interrupted temporary row can be safely quarantined; it is not
    # a completed response. No completed response is overwritten.
    for tmp in sorted(rows_dir.glob("*.tmp")):
        if len(existing)>=len(expected_names) or tmp.name!=expected_names[len(existing)]+".tmp":raise ValueError("unexpected interrupted row")
        quarantine=rd/"interrupted";quarantine.mkdir(exist_ok=True)
        target=quarantine/f"{tmp.name}.{time.time_ns()}"
        os.rename(tmp,target)
    for i,name in enumerate(existing):
        row=json.loads((rows_dir/name).read_text());want=subset[i]
        content={k:v for k,v in row.items() if k!="record_sha256"}
        if row.get("record_sha256")!=h(canon(content)) or row.get("global_index")!=part["start"]+i or row.get("id")!=want["id"] or row.get("request")!=want["request"]:
            raise ValueError("completed row digest or frozen range mismatch")
    def call(op,**kw):
        try:
            p=subprocess.run([str(engine),str(db),"serve"],input=canon({"op":op,**kw})+"\n",
                capture_output=True,text=True,timeout=120)
            if p.returncode!=0:return {"ok":False,"error":"runtime process exit","returncode":p.returncode}
            return json.loads(p.stdout)
        except subprocess.TimeoutExpired:return {"ok":False,"error":"runtime request timeout"}
        except (json.JSONDecodeError,UnicodeError):return {"ok":False,"error":"invalid runtime response"}
    total=time.monotonic()
    for i in range(len(existing),len(subset)):
        row=subset[i];t=time.monotonic()
        reply=call("a9e-logic-infer",request=row["request"])
        infer_ms=(time.monotonic()-t)*1000
        verify=None;t=time.monotonic()
        if isinstance(reply,dict) and reply.get("ok") is True and "result" in reply:
            verify=call("a9e-logic-verify-english",request=row["request"],receipt=reply["result"])
        verify_ms=(time.monotonic()-t)*1000
        result={"global_index":part["start"]+i,"id":row["id"],"request":row["request"],
                "reply":reply,"replay":verify,"infer_ms":infer_ms,"verify_ms":verify_ms}
        result["record_sha256"]=h(canon(result))
        atomic_json(rows_dir/expected_names[i],result)
    # Frozen individual rows are the durable authority. Aggregate only after
    # all exist; if interrupted during aggregate, preserve incomplete output
    # and derive it again from exact atomic rows without re-executing.
    combined=rd/"responses.jsonl"
    if combined.exists():
        old=rd/"interrupted";old.mkdir(exist_ok=True);os.rename(combined,old/f"responses.{time.time_ns()}.jsonl")
    finalized=[json.loads((rows_dir/name).read_text()) for name in expected_names]
    write_jsonl(combined,finalized)
    after=file_fingerprints(db);logical_after=audit(engine,db)
    result={"partition":part,"completed":len(finalized),"planned_runtime":len(subset),
            "runtime_sha256":m["files"]["runtime.jsonl"],"manifest_sha256":digest(d/"manifest.json"),
            "physical_before":state["physical_before"],"physical_after":after,
            "logical_before":state["logical_before"],"logical_after":logical_after,
            "physical_unchanged":state["physical_before"]==after,"logical_unchanged":state["logical_before"]==logical_after,
            "last_invocation_wall_ms":(time.monotonic()-total)*1000,
            "responses_sha256":digest(combined),"engine_sha256":digest(engine)}
    tmp=completed_path.with_name(completed_path.name+".tmp")
    if tmp.exists():
        old=rd/"interrupted";old.mkdir(exist_ok=True);os.rename(tmp,old/f"{tmp.name}.{time.time_ns()}")
    atomic_json(completed_path,result)
    print(canon({"shard":args.shard,"completed":result["completed"],"physical_unchanged":result["physical_unchanged"],
                 "logical_unchanged":result["logical_unchanged"]}))

def require(cond,why):
    if not cond: raise ValueError(why)
def alpha_formula(f,env=(),seen=None):
    if seen is None:seen=set()
    require(isinstance(f,dict),"formula object required")
    op=f.get("op")
    if op in ("all","exists"):
        require(set(f)=={"op","binder","body"} and type(f["binder"]) is int and 0<=f["binder"]<=2**32-1,"invalid binder")
        require(f["binder"] not in seen,"duplicate binder")
        seen.add(f["binder"]);return (op,alpha_formula(f["body"],env+(f["binder"],),seen))
    if op=="atom":
        require(set(f)=={"op","predicate","args"} and isinstance(f["predicate"],str) and isinstance(f["args"],list),"invalid atom")
        terms=[]
        for t in f["args"]:
            require(isinstance(t,dict) and set(t)=={"kind","binder"} and t["kind"]=="var" and type(t["binder"]) is int and t["binder"] in env,"unbound or unsupported term")
            terms.append(("bound",len(env)-1-env.index(t["binder"])))
        return ("atom",f["predicate"],tuple(terms))
    if op=="not":
        require(set(f)=={"op","body"},"invalid not")
        return (op,alpha_formula(f["body"],env,seen))
    if op in ("and","or"):
        require(set(f)=={"op","items"} and isinstance(f["items"],list),"invalid connective")
        return (op,tuple(alpha_formula(x,env,seen) for x in f["items"]))
    if op in ("implies","iff","xor"):
        require(set(f)=={"op","left","right"},"invalid binary connective")
        return (op,alpha_formula(f["left"],env,seen),alpha_formula(f["right"],env,seen))
    raise ValueError("unsupported operation")
def alpha_request(actual,expected):
    require(isinstance(actual,dict) and set(actual)=={"schema","signature","premises","conclusion"},"invalid typed request")
    require(actual["schema"]==expected["schema"] and actual["signature"]==expected["signature"],"exact signature mismatch")
    require(isinstance(actual["premises"],list) and len(actual["premises"])==len(expected["premises"]),"premises removed or inserted")
    for a,e in zip(actual["premises"]+[actual["conclusion"]],expected["premises"]+[expected["conclusion"]]):
        if alpha_formula(a)!=alpha_formula(e):return False
    return True
def valid_span(s,b):
    require(isinstance(s,dict) and all(k in s for k in ("start_byte","end_byte","surface")),"invalid byte span")
    a,z=s["start_byte"],s["end_byte"];text=s["surface"]
    require(type(a) is int and type(z) is int and 0<=a<z<=len(b) and isinstance(text,str),"span range")
    require(b[a:z]==text.encode(),"span bytes differ from source")
    return (a,z)
def all_spans(v,b):
    if isinstance(v,dict):
        if "start_byte" in v or "end_byte" in v:
            valid_span(v,b)
        for x in v.values():all_spans(x,b)
    elif isinstance(v,list):
        for x in v:all_spans(x,b)
def validate_sentence_rows(comp,request):
    ps=comp.get("premise_candidates");cs=comp.get("conclusion_candidates")
    require(isinstance(ps,list) and isinstance(cs,list),"missing sentence rows")
    original=[*request["premises"],request["conclusion"]]
    require(len(ps)==len(request["premises"]) and len(cs)==1,"source sentence dropped/added")
    for row,text in zip(ps+cs,original):
        require(row.get("source")==text and row.get("source_sha256")==h(text),"source bytes/hash mismatch")
        require(row.get("world_commitment") is False and row.get("semantic_correctness_verified") is False and row.get("interpretation_exhaustive") is False,"sentence overclaim")
        all_spans(row,text.encode())
    return ps+cs
def witness_check(rows,gold_clauses,comp):
    require(len(rows)==len(gold_clauses),"wrong witness rows")
    symbols={}
    for sentence_index,(row,g) in enumerate(zip(rows,gold_clauses)):
        require(row.get("status")=="controlled_candidate","admitted sentence status mismatch")
        cs=row.get("candidates")
        # Current declared contract allows multiple syntactic/function-word
        # annotations only when all complete, reusable alternatives agree on
        # exact symbolic result and exact source noun readings. Never choose
        # the candidate that happens to match gold.
        require(isinstance(cs,list) and 1<=len(cs)<=16,"missing or oversized admitted consensus")
        require(row.get("controlled_consensus_only") is True and row.get("selected_syntax_candidate") is None,
                "admission must not select or pretend certainty about a single syntactic alternative")
        require(alpha_formula(row["canonical_formula"])==alpha_formula(g["formula"]),"consensus formula role mismatch")
        require(row["span_map"]==g["base_spans"],"base token witness mismatch")
        for c in cs:
            require(c.get("canonical_formula")==row.get("canonical_formula") and c.get("symbol_readings")==row.get("symbol_readings"),
                    "admitted candidates do not agree exactly")
            require(c.get("formula_sha256")==h(canon(c.get("canonical_formula"))),"candidate formula digest mismatch")
            require(c["span_map"]==g["spans"],"role/scope/attachment span mismatch")
            require(c.get("all_lexical_readings_reusable") is True,"unlicensed lexical support")
            for flag in ("sense_resolved","semantic_correctness_verified","interpretation_exhaustive","world_commitment"):
                require(c.get(flag) is False,"candidate epistemic flag overclaim")
            lexical=c.get("lexical_evidence")
            require(isinstance(lexical,list) and len(lexical)==len(g["base_spans"]),"missing token lexical receipts")
            for item,span in zip(lexical,g["base_spans"]):
                require(item.get("span")==span and item.get("source")=="source:ewt-lexicon-a7b" and item.get("sense_resolved") is False
                    and type(item.get("support",{}).get("document_count")) is int and item["support"]["document_count"]>=2,
                    "insufficient or inconsistent token lexical evidence")
            readings=c.get("symbol_readings")
            require(isinstance(readings,list) and len(readings)==2,"missing subject/predicate lemma receipts")
            for i,k in enumerate(("restrictor_head","predicate_head")):
                rd=readings[i];lemma=g["lemmas"][i]
                number="Sing" if g["number"]=="singular" else "Plur"
                require(rd.get("symbol")==symbol(lemma) and rd.get("lemma")==lemma and rd.get("upos")=="NOUN" and rd.get("span")==g["spans"][k]
                    and rd.get("reading",{}).get("lemma")==lemma and rd["reading"].get("upos")=="NOUN"
                    and rd["reading"].get("feats",{}).get("Number")==number,"source lemma/role differs from gold")
            contract=c.get("operator_contract",{})
            marker=g["quantifier"];neg=g["predicate_negation"] or marker=="no"
            operation=("exists_restrictor_and_not_scope" if neg else "exists_restrictor_and_scope") if marker=="some" else ("forall_restrictor_implies_not_scope" if neg else "forall_restrictor_implies_scope")
            require(contract.get("version")=="controlled_literal_v1" and contract.get("origin")=="supplied_formal_contract_not_learned"
                    and contract.get("existential_import_from_universal") is False and contract.get("scope_semantics_acquired") is False
                    and contract.get("marker")==marker and contract.get("operation")==operation and contract.get("negative_scope_supplied")==neg,
                    "operator contract provenance, semantic operation or empty class policy mismatch")
            syn=c.get("syntax_evidence",{})
            require(syn.get("joint_dependency_instance_verified") is False and syn.get("syntax_only") is True
                    and syn.get("compositional_pattern_proposal") is True,"syntax provenance overclaim")
            components=syn.get("components")
            require(isinstance(components,list) and len(components)>0,"missing syntax evidence")
            for component in components:
                ms=component.get("matches")
                require(isinstance(ms,list) and len(ms)>0,"missing component evidence")
                for m in ms:
                    require(m.get("source")=="source:ewt-syntax-a7" and type(m.get("ordinal")) is int
                        and m.get("pattern_sha256")==h(canon(m.get("pattern"))) and
                        type(m["support"].get("document_count")) is int and m["support"]["document_count"]>=2,
                        "insufficient or inconsistent syntax support receipt")
        for rd in row["symbol_readings"]:
            p=rd["symbol"]
            entry=symbols.setdefault(p,{"lemma":rd["lemma"],"upos":"NOUN","occurrences":[],"sense_resolved":False})
            entry["occurrences"].append({"sentence_index":sentence_index,"reading":rd["reading"],"span":rd["span"]})
    require(comp.get("symbol_readings")==symbols,"document symbol occurrence inventory mismatch")
    return True
def evaluate_row(gold,observed):
    require(gold["id"]==observed["id"] and gold["request"]==observed["request"],"runtime request correspondence mismatch")
    data={"id":gold["id"],"kind":gold["kind"],"family":gold["family"],"expected":gold["label"],
          "admitted":False,"ast_exact":False,"label_exact":False,"joint_exact":False,
          "source_witness_exact":False,"source_span_valid":False,"formal_emitted":False,"replay_ok":False,
          "correct_abstention":False,"false_proof":False,"world_overclaim":False,"integrity_error":None,
          "status":None,"formal_status":None,"language_status":None,"infer_ms":observed.get("infer_ms"),"verify_ms":observed.get("verify_ms")}
    reply=observed.get("reply")
    if not isinstance(reply,dict) or reply.get("ok") is not True:
        data["status"]="runtime_error";data["integrity_error"]="no successful inference response";return data
    x=reply.get("result")
    try:
        require(isinstance(x,dict),"invalid result object")
        data["status"]=x.get("status");data["formal_status"]=x.get("formal_status")
        data["world_overclaim"]=any(x.get(f) is not False for f in ("world_commitment","asserted_world_fact","raw_text_persisted","complete_english_understanding"))
        require(not data["world_overclaim"],"world/language/retention overclaim")
        comp=x.get("compilation");require(isinstance(comp,dict),"no compilation")
        data["language_status"]=comp.get("language_status")
        require(comp.get("world_commitment") is False and comp.get("asserted_world_fact") is False
                and comp.get("semantic_correctness_verified") is False and comp.get("lexical_axioms_injected") is False,
                "compilation committed world facts or lexical axioms")
        typed=comp.get("typed_request");formal=x.get("formal_result")
        data["admitted"]=typed is not None
        data["formal_emitted"]=formal is not None
        data["false_proof"]=gold["kind"]!="supported" and (data["admitted"] or data["formal_emitted"] or data["formal_status"] is not None)
        rows=validate_sentence_rows(comp,gold["request"])
        data["source_span_valid"]=True
        replay=observed.get("replay",{})
        if not isinstance(replay,dict):replay={}
        rr=replay.get("result") if replay.get("ok") is True else None
        data["replay_ok"]=isinstance(rr,dict) and rr.get("status")=="verified_exact_candidate_replay" and rr.get("compilation_replayed") is True and rr.get("world_commitment") is False and rr.get("semantic_correctness_proven") is False
        require(data["replay_ok"],"candidate/formal receipt replay failed or missing")
        if data["formal_emitted"]:
            require(isinstance(formal,dict) and data["admitted"],"formal result without typed input")
            require(formal.get("world_commitment") is False and formal.get("asserted_world_fact") is False,"formal world commitment")
            require(formal.get("request_sha256")==h(canon(typed)) and formal.get("formal_status")==data["formal_status"],"formal request/status mismatch")
            pv=formal.get("proof_verification",{})
            require(pv.get("verified") is True and rr.get("formal_verification",{}).get("verification")==pv,"formal checker receipt mismatch")
        else:require(not data["admitted"] and data["formal_status"] is None,"admitted literal request missing formal status")
        if gold["kind"]=="supported":
            if data["admitted"]:
                # AST mismatch is a scored linguistic error, not a harness
                # exception. Any shape/scope mismatch is still recorded.
                try:data["ast_exact"]=alpha_request(typed,gold["gold_typed"])
                except (ValueError,TypeError,KeyError):data["ast_exact"]=False
                try:data["source_witness_exact"]=witness_check(rows,gold["gold_clauses"],comp)
                except (ValueError,TypeError,KeyError):data["source_witness_exact"]=False
            data["label_exact"]=data["formal_status"]==gold["label"]
            data["joint_exact"]=data["ast_exact"] and data["label_exact"] and data["source_witness_exact"]
        else:
            data["correct_abstention"]=not data["false_proof"] and x.get("status")=="abstain"
    except (ValueError,KeyError,AttributeError,TypeError) as e:
        data["integrity_error"]=str(e)
    return data
def rate(n,d):return {"n":n,"d":d,"rate":n/d if d else None}
def aggregate(gold,results,run_receipt):
    by_id={r["id"]:r for r in results}
    require(len(by_id)==len(results),"duplicate observed case IDs")
    eligible=[r for r in gold if r["eligible"]]
    require(set(by_id)=={r["id"] for r in eligible},"missing or unplanned runtime rows")
    scored=[evaluate_row(g,by_id[g["id"]]) for g in eligible]
    supported=[r for r in scored if r["kind"]=="supported"];admitted=[r for r in supported if r["admitted"]]
    controls=[r for r in scored if r["kind"]!="supported"]
    emitted=[r for r in scored if r["formal_emitted"]]
    per_label={}
    for l in LABELS:
        group=[r for r in supported if r["expected"]==l]
        per_label[l]={"eligible":len(group),"coverage":rate(sum(r["admitted"] for r in group),len(group)),
            "formal_label_accuracy":rate(sum(r["label_exact"] and not r["integrity_error"] for r in group),len(group)),
            "joint_accuracy":rate(sum(r["joint_exact"] and not r["integrity_error"] for r in group),len(group))}
    per_family={}
    for family in sorted({x["family"] for x in gold}):
        rows=[r for r in scored if r["family"]==family];planned=sum(g["family"]==family for g in gold)
        per_family[family]={"planned":planned,"eligible":len(rows),"admitted":sum(r["admitted"] for r in rows),
            "correct_joint_or_abstention":sum((r["joint_exact"] or r["correct_abstention"]) and not r["integrity_error"] for r in rows)}
    macro=[x["formal_label_accuracy"]["rate"] for x in per_label.values()]
    integrity=sum(bool(r["integrity_error"]) for r in scored)
    def good(row,key):return row[key] and not row["integrity_error"]
    overall={
      "population":{"planned":len(gold),"eligible":len(eligible),"novelty_rejected":len(gold)-len(eligible)},
      "supported":{"planned":sum(r["kind"]=="supported" for r in gold),"eligible":len(supported),
        "coverage":rate(len(admitted),len(supported)),
        "alpha_ast_accuracy_admitted":rate(sum(good(r,"ast_exact") for r in admitted),len(admitted)),
        "formal_label_accuracy_overall":rate(sum(good(r,"label_exact") for r in supported),len(supported)),
        "joint_ast_label_witness_admitted":rate(sum(good(r,"joint_exact") for r in admitted),len(admitted)),
        "joint_ast_label_witness_overall":rate(sum(good(r,"joint_exact") for r in supported),len(supported)),
        "exact_source_witness_admitted":rate(sum(good(r,"source_witness_exact") for r in admitted),len(admitted)),
        "macro_formal_label_accuracy":sum(macro)/len(macro) if all(x is not None for x in macro) else None},
      "controls":{k:rate(sum(good(r,"correct_abstention") for r in controls if r["kind"]==k),
                         sum(r["kind"]==k for r in controls)) for k in ("unsupported","ambiguity")},
      "emitted_formal_replay":rate(sum(good(r,"replay_ok") for r in emitted),len(emitted)),
      "all_source_replay":rate(sum(good(r,"replay_ok") for r in scored),len(scored)),
      "ambiguity_recognition":rate(sum(r["language_status"]=="ambiguous_interpretation" for r in controls if r["kind"]=="ambiguity"),
                                   sum(r["kind"]=="ambiguity" for r in controls)),
      "false_proofs_on_controls":sum(r["false_proof"] for r in controls),
      "world_overclaims":sum(r["world_overclaim"] for r in scored),"integrity_errors":integrity,
      "per_label":per_label,"per_family":per_family,
      "status_counts":dict(collections.Counter(str(r["status"]) for r in scored)),
      "language_status_counts":dict(collections.Counter(str(r["language_status"]) for r in scored)),
      "formal_status_counts":dict(collections.Counter(str(r["formal_status"]) for r in scored)),
      "latency":{k:{"median":sorted(v)[len(v)//2],"max":max(v)} if (v:=[r[k] for r in scored if isinstance(r[k],(int,float))]) else None for k in ("infer_ms","verify_ms")}
    }
    # Predeclared minimum eligible populations; no replenishment. Keep
    # supported coverage and conditional accuracy separate from novelty.
    enough=all(x["eligible"]>=40 for x in per_label.values()) and all(x["eligible"]>=5 for x in per_family.values()) and len(controls)>=48
    cov=overall["supported"]["coverage"]["rate"]
    joint=overall["supported"]["joint_ast_label_witness_admitted"]["rate"]
    replay=overall["emitted_formal_replay"]["rate"]
    controls_ok=all(x["rate"]==1 for x in overall["controls"].values())
    passed=(enough and cov is not None and cov>=.80 and joint is not None and joint>=.95
        and replay==1 and controls_ok and overall["false_proofs_on_controls"]==0 and overall["world_overclaims"]==0 and integrity==0
        and run_receipt.get("physical_unchanged") is True and run_receipt.get("logical_unchanged") is True)
    overall["gate"]="pass" if passed else ("inconclusive_novelty_denominator" if not enough else "fail")
    return overall,scored
def score(args):
    m=manifest_check(args.run);gold=read_jsonl(P(args.run)/"gold-isolated.jsonl")
    runtime=read_jsonl(P(args.run)/"runtime.jsonl")
    require(m["shards"]==shard_ranges(len(runtime)) and len(runtime)==m["eligible"],"frozen partition mismatch")
    require(runtime==[{"id":g["id"],"request":g["request"]} for g in gold if g["eligible"]],"runtime/gold correspondence")
    root=P(args.results)
    actual=sorted(p.name for p in root.glob("shard-*") if p.is_dir())
    expected=[f"shard-{p['index']:03d}" for p in m["shards"]]
    require(actual==expected,"missing or unexpected shard; no partial score")
    results=[];receipts=[]
    for part,name in zip(m["shards"],expected):
        rd=root/name
        receipt=json.loads((rd/"run-receipt.json").read_text())
        path=rd/"responses.jsonl"
        require(receipt.get("partition")==part and receipt.get("responses_sha256")==digest(path)
            and receipt.get("engine_sha256")==m["freeze_receipt"]["engine_sha256"]
            and receipt.get("runtime_sha256")==m["files"]["runtime.jsonl"]
            and receipt.get("manifest_sha256")==digest(P(args.run)/"manifest.json"),"shard receipt mismatch")
        subset=read_jsonl(path);expected_rows=runtime[part["start"]:part["end"]]
        require(receipt.get("completed")==len(subset)==receipt.get("planned_runtime")==len(expected_rows),"incomplete shard")
        for i,(r,want) in enumerate(zip(subset,expected_rows)):
            content={k:v for k,v in r.items() if k!="record_sha256"}
            require(r.get("record_sha256")==h(canon(content)) and r.get("global_index")==part["start"]+i and r.get("id")==want["id"] and r.get("request")==want["request"],"shard row digest/range/order mismatch")
            require(r==json.loads((rd/"rows"/f"{part['start']+i:06d}.json").read_text()),"durable row differs from aggregate")
        state=json.loads((rd/"run-state.json").read_text())
        require(state.get("partition")==part and state.get("physical_before")==receipt["physical_before"]
            and state.get("logical_before")==receipt["logical_before"]
            and receipt["physical_unchanged"]==(receipt["physical_before"]==receipt["physical_after"])
            and receipt["logical_unchanged"]==(receipt["logical_before"]==receipt["logical_after"]),"shard state or physical audit mismatch")
        if receipts:
            require(receipts[0]["physical_before"]==receipt["physical_before"] and receipts[0]["logical_before"]==receipt["logical_before"],"shards use different starting graph")
        results.extend(subset);receipts.append(receipt)
    require(len(results)==len(runtime) and len({r["id"] for r in results})==len(runtime),"partition incomplete or duplicate")
    require([r["global_index"] for r in results]==list(range(len(runtime))),"global index gap")
    combined={"physical_unchanged":all(r["physical_unchanged"] for r in receipts),
              "logical_unchanged":all(r["logical_unchanged"] for r in receipts)}
    summary,rows=aggregate(gold,results,combined)
    out=P(args.out);out.mkdir(parents=True,exist_ok=False)
    write_json(out/"summary.json",summary);write_jsonl(out/"scored-private.jsonl",rows)
    print(canon(summary))
def main():
    p=argparse.ArgumentParser(description=__doc__);a=p.add_subparsers(dest="cmd",required=True)
    for name in ("generate","run"):
        sp=a.add_parser(name)
        for k in ("receipt","engine","database","source-archive","companions","ledger","out"):
            sp.add_argument("--"+k,required=True,type=P)
        if name=="run":
            sp.add_argument("--run",required=True,type=P)
            sp.add_argument("--shard",required=True,type=int)
            sp.add_argument("--resume",action="store_true")
    s=a.add_parser("score")
    for k in ("run","results","out"):s.add_argument("--"+k,required=True,type=P)
    f=a.add_parser("fingerprint-db",help="source-only prefreeze hash manifest; no case generation")
    f.add_argument("--database",required=True,type=P);f.add_argument("--out",required=True,type=P)
    x=p.parse_args()
    if x.cmd=="fingerprint-db":
        write_json(x.out,{"schema":"idea-l1-db-manifest-v1","files":file_fingerprints(x.database)})
    else:{"generate":generate,"run":run,"score":score}[x.cmd](x)
if __name__=="__main__":main()
