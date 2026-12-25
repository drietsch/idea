#!/usr/bin/env python3
"""Source-only prospective A9j independent finite invention evaluation.

No independent population is materialized by importing this file, from tests,
or by fingerprint-db. generate is gated by a root-authorized exact durable
candidate freeze; its fresh seed is supplied only after that freeze.
"""
import argparse
import collections
import fcntl
import hashlib
import itertools
import json
import os
import pathlib
import re
import selectors
import shutil
import signal
import statistics
import subprocess
import time
import zipfile

P = pathlib.Path
HERE=P(__file__).parent.resolve()
MODE="IDEA-A9j-independent-program-invention-v1"
SCHEMA="idea-a9j-procedural-spec-v1"
DOMAIN="finite_complete_set_world_1_to_4_v1"
GRAMMAR="a9j-complete-two-literal-set-grammar-v1"
CATALOG_COUNT=17496
LITERAL_CLASSES=182
WORLD_COUNT=340
MAX_OBS=64
MAX_PARTITION=5_000_000
REQUEST_TIMEOUT=120
SHARD_SIZE=4
SUPPORTED_COUNTS={"literal":12,"composite":28}
CONTROLS=("all_unknown","partial_ambiguous","same_world_conflict","identity_sensitive",
          "invariant_out_of_grammar","constant_true","constant_false","malformed_duplicate",
          "malformed_membership","incomplete_apply","oversized_apply","bad_feedback",
          "stale_policy_correction")
LINEAGE="independent-count-cell-controller-v1"
DEV_PROFILES=("all_pass","any_pass","no_overlap","has_failed_member","all_nonempty","exactly_one_pass",
              "mixed_required","two_pass_and_failure","both_overlap_and_external_scope","one_or_no_failure")
# Each coefficient vector independently counts membership cells
# (neither, R only, S only, both). Explicit 15 syntactic set-cardinality
# terms include mathematical duplicates, preserving the grammar inventory.
# We do NOT invoke the app interpreter, read its candidate table or generate
# target ASTs. Controllers are predicates over independent integer counts.
COUNT_TERMS=(
 ("u",(1,1,1,1)),("r",(0,1,0,1)),("s",(0,0,1,1)),
 ("u_or_r",(1,1,1,1)),("u_or_s",(1,1,1,1)),("r_or_s",(0,1,1,1)),
 ("u_and_r",(0,1,0,1)),("u_and_s",(0,0,1,1)),("r_and_s",(0,0,0,1)),
 ("u_minus_r",(1,0,1,0)),("r_minus_u",(0,0,0,0)),
 ("u_minus_s",(1,1,0,0)),("s_minus_u",(0,0,0,0)),
 ("r_minus_s",(0,1,0,0)),("s_minus_r",(0,0,1,0)),
 ("const0",0),("const1",1),("const2",2),
)
TERMS=dict(COUNT_TERMS)
ID_RE=re.compile(r"^[A-Za-z0-9._-]{1,80}$")
def require(x,msg):
    if not x:raise ValueError(msg)
def canon(x,sort=True):
    return json.dumps(x,ensure_ascii=False,sort_keys=sort,separators=(",",":"),allow_nan=False)
def h(x):return hashlib.sha256(x.encode("utf-8") if isinstance(x,str) else x).hexdigest()
def digest(path):
    d=hashlib.sha256()
    with P(path).open("rb") as f:
        for b in iter(lambda:f.read(1<<20),b""):d.update(b)
    return d.hexdigest()
def read_json(p):return json.loads(P(p).read_text(encoding="utf-8"))
def fsync_dir(d):
    fd=os.open(str(d),os.O_RDONLY)
    try:os.fsync(fd)
    finally:os.close(fd)
def atomic_json(path,obj):
    p=P(path);p.parent.mkdir(parents=True,exist_ok=True)
    require(not p.exists(),f"immutable output exists: {p}")
    t=p.with_name(p.name+".tmp")
    with t.open("x",encoding="utf-8") as f:
        f.write(canon(obj)+"\n");f.flush();os.fsync(f.fileno())
    # No concurrent workers within this output root; hard link is also
    # exclusive, so a replacement race cannot overwrite a finalized row.
    os.link(t,p);t.unlink();fsync_dir(p.parent)
def quarantine_temp(temp,folder,expected_unfinalized=None):
    """Recover only a known tool-created temp. A completed hard-link twin
    must match byte-for-byte; never alter its finalized authority."""
    final=temp.with_name(temp.name.removesuffix(".tmp"))
    if final.exists():require(digest(final)==digest(temp),"partial temp differs from finalized authority")
    else:require(expected_unfinalized is not None and final.name==expected_unfinalized,"foreign unfinalized temp")
    q=folder/"interrupted";q.mkdir(exist_ok=True)
    os.rename(temp,q/f"{temp.name}.{time.time_ns()}")
def recover_single_temp(path,folder):
    temp=path.with_name(path.name+".tmp")
    if temp.exists():quarantine_temp(temp,folder,path.name)
def verify_record(x,field):
    require(isinstance(x,dict) and x.get(field)==h(canon({k:v for k,v in x.items() if k!=field})),f"{field} digest mismatch")
def sealed(x,field):
    x=dict(x);require(field not in x,"digest already present");x[field]=h(canon(x));return x

def normalized_world(w,domain=True):
    require(isinstance(w,dict) and set(w)=={"universe","restrictor","scope","complete_membership"},"world fields")
    v={}
    for k in ("universe","restrictor","scope"):
        xs=w[k];require(isinstance(xs,list) and all(isinstance(s,str) and ID_RE.fullmatch(s) for s in xs),"invalid world ID")
        require(len(xs)==len(set(xs)),"duplicate membership");v[k]=sorted(xs)
    v["complete_membership"]=w["complete_membership"]
    require(type(v["complete_membership"]) is bool and 1<=len(v["universe"])<=64,"invalid world envelope")
    require(set(v["restrictor"])<=set(v["universe"]) and set(v["scope"])<=set(v["universe"]),"membership outside universe")
    if domain:require(v["complete_membership"] and len(v["universe"])<=4,"outside finite complete oracle domain")
    return v
def world_counts(w):
    # Independent arithmetic scan over actual IDs; no bit-mask set interpreter.
    v=normalized_world(w);cells=[0,0,0,0]
    for e in v["universe"]:
        i=(1 if e in v["restrictor"] else 0)+(2 if e in v["scope"] else 0)
        cells[i]+=1
    return tuple(cells)
def pool():
    """Called only by authorized generator/runtime/score; 340 exact app-order
    worlds. Mechanics tests use their own tiny authored objects, not this."""
    out=[]
    for n in range(1,5):
        universe=[f"j{i}" for i in range(n)]
        for code in range(4**n):
            r=[];s=[]
            for i,x in enumerate(universe):
                cell=(code//(4**i))%4
                if cell%2:r.append(x)
                if cell>=2:s.append(x)
            out.append({"universe":universe[:],"restrictor":r,"scope":s,"complete_membership":True})
    require(len(out)==WORLD_COUNT and len({world_counts(w) for w in out})==69,"pool inventory mismatch")
    return out
def term(t,c):
    x=TERMS[t]
    return x if type(x) is int else sum(a*b for a,b in zip(x,c))
def compare(op,a,b):
    if op=="eq":return a==b
    if op=="gt":return a>b
    if op=="lt":return a<b
    raise ValueError("unapproved count comparison")
def controller_eval(d,w):
    """Evaluator-owned private controller. The app receives only truth bools
    on worlds selected by procedural-next (except explicit control challenges)."""
    c=world_counts(w)
    return controller_counts(d,c)
def controller_counts(d,c):
    kind=d["kind"]
    if kind=="literal":
        t=compare(d["comparison"],term(d["left"],c),term(d["right"],c))
        return not t if d["negate"] else t
    if kind in ("and","or"):
        a=controller_counts(d["a"],c);b=controller_counts(d["b"],c)
        return a and b if kind=="and" else a or b
    if kind=="constant":return d["value"]
    raise ValueError("unapproved independent controller")
def dev_truth(name,c):
    _,r_only,s_only,both=c
    return {
        "all_pass":r_only==0,"any_pass":both>0,"no_overlap":both==0,
        "has_failed_member":r_only>0,"all_nonempty":r_only==0 and both>0,
        "exactly_one_pass":both==1,"mixed_required":r_only>0 and both>0,
        "two_pass_and_failure":both>=2 and r_only>0,
        "both_overlap_and_external_scope":both>0 and s_only>0,
        "one_or_no_failure":both==1 or r_only==0,
    }[name]
def vector_from_truths(ts):return sum(int(bool(t))<<i for i,t in enumerate(ts))
def behavior_hex(bits,n=WORLD_COUNT):
    require(type(bits) is int and 0<=bits<1<<n,"invalid finite behavior bits")
    return "".join(f"{(bits>>(64*i))&((1<<64)-1):016x}" for i in range((n+63)//64))
def behavior_sha(bits,n=WORLD_COUNT):
    # Reconstruct the Rust typed Bits::hex then sha(&String); JSON string hash.
    return h(canon(behavior_hex(bits,n),sort=False))
def target_vector(d,worlds):return vector_from_truths(controller_eval(d,w) for w in worlds)
def controller_lineage(d):return h(canon({"generator":LINEAGE,"controller":d}))
def dev_review(dev):
    require(dev.get("schema")=="idea-a9j-development-target-exclusions-v1" and dev.get("known_hypothesis_catalog_is_not_target_exposure") is True,"exact development target exposure manifest required")
    entries=dev.get("exclude_observed_target_behaviors_and_controller_lineages")
    require(isinstance(entries,list) and dev.get("development_target_count")==len(entries)==10 and dev.get("development_world_label_count")==3400 and [x["profile"] for x in entries]==list(DEV_PROFILES),"known development controller identities mismatch")
    for x in entries:
        require(x["target_behavior_id"]=="b-"+x["finite_behavior_sha256"] and all(re.fullmatch(r"[a-f0-9]{64}",x[k]) for k in ("finite_behavior_sha256","controller_lineage_sha256")),"invalid authored target fingerprint")
    require(len({x["finite_behavior_sha256"] for x in entries})==10 and len({x["controller_lineage_sha256"] for x in entries})==10,"duplicate authored exposure target")
    require(all(re.fullmatch(r"[a-f0-9]{64}",dev.get(k,"")) for k in ("finite_domain_pool_sha256","known_catalog_sha256","source_module_sha256","source_exposure_sha256")),"missing frozen operational source fingerprint")
    extra=dev.get("additional_exposed_behavior_sha256",[]);lineages=dev.get("additional_exposed_controller_lineage_sha256",[])
    for q in (extra,lineages):
        require(isinstance(q,list) and len(q)==len(set(q)) and all(isinstance(x,str) and re.fullmatch(r"[a-f0-9]{64}",x) for x in q),"invalid extra operational exposure fingerprints")
    return set(extra)|{x["finite_behavior_sha256"] for x in entries},set(lineages)|{x["controller_lineage_sha256"] for x in entries}
def check_dev_worlds(dev,worlds):
    # Independently recompute the already exposed operational profile vectors
    # only AFTER authorization. Do not derive any new target before freeze.
    require(typed_hash([{"id":world_id(w),"world":ordered_world(w)} for w in worlds])==dev["finite_domain_pool_sha256"],"independent exact pool SHA mismatch")
    for x in dev["exclude_observed_target_behaviors_and_controller_lineages"]:
        bits=vector_from_truths(dev_truth(x["profile"],world_counts(w)) for w in worlds)
        require(behavior_sha(bits)==x["finite_behavior_sha256"],"known authored target finite behavior mismatch")

def catalog(worlds):
    """Independent arithmetic quotient, no app candidate or target ASTs."""
    counts=[world_counts(w) for w in worlds];n=len(worlds);full=(1<<n)-1
    values={t:[term(t,c) for c in counts] for t,_ in COUNT_TERMS}
    literals={};forms=0
    for (a,av),(b,bv) in itertools.combinations(COUNT_TERMS,2):
        if type(av) is int and type(bv) is int:continue
        for cmp in ("eq","gt","lt"):
            bits=vector_from_truths(compare(cmp,x,y) for x,y in zip(values[a],values[b]))
            for neg in (False,True):
                desc={"kind":"literal","comparison":cmp,"left":a,"right":b,"negate":neg}
                literals.setdefault(full^bits if neg else bits,desc);forms+=1
    require(forms==900 and len(literals)==LITERAL_CLASSES,"independent literal inventory mismatch")
    complete=dict(literals)
    for (a,ad),(b,bd) in itertools.combinations(sorted(literals.items()),2):
        complete.setdefault(a&b,{"kind":"and","a":ad,"b":bd})
        complete.setdefault(a|b,{"kind":"or","a":ad,"b":bd})
    require(len(complete)==CATALOG_COUNT,"independent finite catalog mismatch")
    return literals,complete

# Separate AST scorer: interpret returned typed AST through integer
# membership-cell coefficient vectors. No invocation of app code, no target
# descriptor re-use, strict schema + grammar validation; preserve Rust
# serialization order for exact typed AST digest.
SET_NAMES=("universe","restrictor","scope")
SET_COEFF={"universe":(1,1,1,1),"restrictor":(0,1,0,1),"scope":(0,0,1,1)}
def ast_set(s,c):
    require(isinstance(s,dict),"set AST object")
    o=s.get("op")
    if o=="variable":
        require(set(s)=={"op","var"} and s["var"] in SET_COEFF,"set variable")
        return {"op":o,"var":s["var"]},sum(a*b for a,b in zip(SET_COEFF[s["var"]],c)),1,1,(0,SET_NAMES.index(s["var"]))
    require(o in ("intersection","union","difference") and set(s)=={"op","left","right"},"set AST shape")
    a,b=s["left"],s["right"];require(a in SET_COEFF and b in SET_COEFF and a!=b,"set operands")
    ai,bi=SET_NAMES.index(a),SET_NAMES.index(b)
    require(o=="difference" or ai<bi,"noncanonical commutative set")
    coeff=[(x*y if o=="intersection" else max(x,y) if o=="union" else x*(1-y)) for x,y in zip(SET_COEFF[a],SET_COEFF[b])]
    rank={"intersection":1,"union":2,"difference":3}[o]
    return {"op":o,"left":a,"right":b},sum(x*y for x,y in zip(coeff,c)),3,2,(rank,ai,bi)
def ast_nat(x,c):
    require(isinstance(x,dict),"natural AST object");o=x.get("op")
    if o=="constant":
        require(set(x)=={"op","value"} and type(x["value"]) is int and 0<=x["value"]<=2,"nat constant")
        return {"op":o,"value":x["value"]},x["value"],1,1,(1,x["value"])
    require(o=="cardinality" and set(x)=={"op","set"},"natural AST shape")
    s,v,n,d,k=ast_set(x["set"],c)
    return {"op":o,"set":s},v,n+1,d+1,(0,k)
def ast_atom(x,c):
    require(isinstance(x,dict) and set(x)=={"op","left","right"} and x["op"] in ("equal","greater_than"),"atom shape")
    a,av,an,ad,ak=ast_nat(x["left"],c);b,bv,bn,bd,bk=ast_nat(x["right"],c)
    require(ak!=bk and not (ak[0]==bk[0]==1),"invalid atom operands")
    o=x["op"];require(o!="equal" or ak<bk,"noncanonical equality")
    return {"op":o,"left":a,"right":b},av==bv if o=="equal" else av>bv,1+an+bn,1+max(ad,bd),(0 if o=="equal" else 1,ak,bk)
def ast_literal(x,c):
    require(isinstance(x,dict) and set(x)=={"op","atom"} and x["op"] in ("atom","not"),"literal shape")
    a,t,n,d,k=ast_atom(x["atom"],c);neg=x["op"]=="not"
    return {"op":x["op"],"atom":a},not t if neg else t,n+int(neg),d+int(neg),(int(neg),k)
def ast_program(x,c):
    require(isinstance(x,dict),"program object");o=x.get("op")
    if o=="literal":
        require(set(x)=={"op","literal"},"single literal shape")
        l,t,n,d,_=ast_literal(x["literal"],c)
        return {"op":o,"literal":l},t,n,d
    require(o in ("and","or") and set(x)=={"op","left","right"},"composite program shape")
    a,av,an,ad,ak=ast_literal(x["left"],c);b,bv,bn,bd,bk=ast_literal(x["right"],c)
    require(ak<bk,"noncanonical composite operands")
    n=1+an+bn;d=1+max(ad,bd);require(n<=21 and d<=6,"AST grammar budget violation")
    return {"op":o,"left":a,"right":b},av and bv if o=="and" else av or bv,n,d
def ast_evaluate(x,w):return ast_program(x,world_counts(w))[1]
def ast_proof(candidate,proof,worlds,lit,complete):
    require(isinstance(candidate,dict) and isinstance(proof,dict),"missing typed candidate/proof")
    ast=candidate["representative_ast"]
    ordered,_,nodes,depth=ast_program(ast,world_counts(worlds[0]))
    require(nodes<=21 and depth<=6,"AST limits")
    sha_ast=h(canon(ordered,sort=False))
    bits=vector_from_truths(ast_evaluate(ast,w) for w in worlds)
    bsha=behavior_sha(bits)
    require(bits in complete,"returned behavior outside independently complete grammar")
    require(candidate.get("representative_ast_sha256")==sha_ast and candidate.get("finite_behavior_sha256")==bsha and candidate.get("behavior_id")=="b-"+bsha,"AST/behavior hash mismatch")
    require(candidate.get("nodes")==nodes and candidate.get("depth")==depth and candidate.get("composite")==(ast["op"]!="literal"),"AST size/depth mismatched")
    # Canonical representative minimizes nodes; if returned composite is
    # equivalent to a literal, a smaller/literal representative might tie,
    # so do not impose additional undocumented representative preference.
    require(type(candidate.get("generated_equivalent_representative_forms")) is int and candidate["generated_equivalent_representative_forms"]>=1,"candidate equivalence count")
    require(proof.get("worlds_checked")==WORLD_COUNT and proof.get("direct_and_learner_ast_node_steps")==2*WORLD_COUNT*nodes and proof.get("finite_behavior_sha256")==bsha and proof.get("representative_ast_sha256")==sha_ast and proof.get("complete_frozen_domain_equivalence") is True and proof.get("unbounded_equivalence_claimed") is False,"finite proof receipt mismatch")
    return bits,{"ast_nodes":nodes,"ast_depth":depth,"literal_behavior":bits in lit,"behavior_sha256":bsha}

def ordered_world(w,domain=True):
    # typed World struct's order, not generic sorted Value map.
    v=normalized_world(w,domain)
    return {k:v[k] for k in ("universe","restrictor","scope","complete_membership")}
def world_id(w):return "astworld-"+h(canon(ordered_world(w),sort=False))[:32]
def rank(seed,*parts):return h(seed+b"\0"+canon(parts).encode())
def partition(n):return [{"shard":i//SHARD_SIZE,"start":i,"end":min(i+SHARD_SIZE,n)} for i in range(0,n,SHARD_SIZE)]
def supported_population_order(literals,complete,excluded_sha,excluded_lineage,seed):
    """Fixed deterministic predeclared selection on independent arithmetic
    behavior signatures; called only after authorized generation or full score."""
    full=(1<<WORLD_COUNT)-1
    excluded={b for b,d in complete.items() if behavior_sha(b) in excluded_sha or controller_lineage(d) in excluded_lineage}
    selected=[]
    for stratum,num in SUPPORTED_COUNTS.items():
        eligible=[b for b in complete if b not in excluded and b not in (0,full) and (b in literals)==(stratum=="literal")]
        eligible.sort(key=lambda b:(rank(seed,"target",stratum,behavior_sha(b)),behavior_sha(b)))
        require(len(eligible)>=num,"insufficient novelty stratum; no generation")
        selected.extend((stratum,b) for b in eligible[:num])
    require(len({b for _,b in selected})==sum(SUPPORTED_COUNTS.values()),"target behavior duplicate")
    return selected,excluded
def panel(bits,worlds,seed,tag):
    selected=[]
    predicates=(lambda i,w:bool((bits>>i)&1),lambda i,w:not bool((bits>>i)&1),
                lambda i,w:not w["restrictor"],lambda i,w:world_counts(w)[1]>0 and world_counts(w)[3]>0)
    for j,p in enumerate(predicates):
        eligible=[i for i,w in enumerate(worlds) if i not in selected and p(i,w)]
        require(eligible,"panel stratum has no distinct world")
        selected.append(min(eligible,key=lambda i:(rank(seed,"panel",tag,j,i),i)))
    return selected

def fingerprint_db(db):
    p=P(db).resolve();require(p.is_file(),"frozen database missing")
    # Frozen candidate's isolated parent must contain only the DB and its
    # immutable companion files. Lock artifacts excluded, not WAL/data.
    files={}
    for f in sorted(p.parent.rglob("*")):
        require(not f.is_symlink(),"unexpected symlink in graph companion directory")
        if f.is_file() and not f.name.endswith((".lock",".idea.lock")):
            files[str(f.relative_to(p.parent))]={"bytes":f.stat().st_size,"sha256":digest(f)}
    return {"schema":"idea-a9j-procedural-db-manifest-v1","main":p.name,"files":files}
def freeze(args):
    r=read_json(args.receipt)
    require(r.get("mode")==MODE and r.get("heldout_generation_authorized") is True and
            isinstance(r.get("freeze_utc"),str) and r["freeze_utc"] and
            isinstance(r.get("durable_receipt_id"),str) and r["durable_receipt_id"] and
            r.get("grammar_version")==GRAMMAR and r.get("operational_domain")==DOMAIN,
            "root-authorized durable exact freeze required")
    inputs={"engine_sha256":args.engine,"database_sha256":args.database,
        "source_archive_sha256":args.source_archive,"companion_manifest_sha256":args.companions,
        "ledger_sha256":args.ledger,"development_targets_sha256":args.development_targets,
        "core_module_sha256":args.core_module,"generator_sha256":HERE/"procedural_gate.py","protocol_sha256":HERE/"PROTOCOL.md",
        "test_sha256":HERE/"test_mechanics.py","authored_exposure_sha256":HERE/"DEV-EXPOSURE.json"}
    for k,p in inputs.items():require(r.get(k)==digest(p),f"exact candidate freeze mismatch: {k}")
    require(read_json(args.companions)==fingerprint_db(args.database),"frozen companion inventory mismatch")
    dev=read_json(args.development_targets);dev_review(dev)
    require(r.get("core_module_sha256")==dev["source_module_sha256"] and r.get("catalog_sha256")==dev["known_catalog_sha256"] and
            r.get("experiment_pool_sha256")==dev["finite_domain_pool_sha256"],"core module/catalog/pool freeze mismatch")
    # Verify the exact same core source also appears in the frozen archive,
    # without reading any other archive member.
    with zipfile.ZipFile(args.source_archive) as z:
        names=[n for n in z.namelist() if n.endswith("Rust-Research/src/idea/a9_procedural_invent.rs")]
        require(len(names)==1 and h(z.read(names[0]))==r["core_module_sha256"],"frozen archive core source mismatch")
    return r,dev

def generate(args):
    # Authorization and all frozen input fingerprints are checked BEFORE
    # reading the post-freeze seed, building worlds or materializing targets.
    receipt,dev=freeze(args)
    out=P(args.out);require(not out.exists(),"fresh private output directory required")
    seed=P(args.seed_file).read_bytes()
    require(16<=len(seed)<=256,"post-freeze random seed must be 16..256 bytes")
    worlds=pool();check_dev_worlds(dev,worlds);literals,complete=catalog(worlds);full=(1<<WORLD_COUNT)-1
    excluded_sha,excluded_lineage=dev_review(dev)
    dev_bits={vector_from_truths(dev_truth(p,world_counts(w)) for w in worlds) for p in DEV_PROFILES}
    require(len(dev_bits)==10 and dev_bits<=set(complete),"known authored behavior exposure mismatch")
    # Fixed independent strata, all nonconstant: 12 single-literal behaviors
    # and 28 requiring compositions. Eligibility is a deduplicated behavior,
    # not a renamed ID or distinct AST for the same finite signature.
    selected,excluded=supported_population_order(literals,complete,excluded_sha,excluded_lineage,seed)
    require(dev_bits<=excluded,"known ten target behaviors not all excluded")
    # One separate nonconstant composition target for the stale receipt
    # control. It never counts in the 40 supported numerator/denominator.
    used={b for _,b in selected}
    eligible=[b for b in complete if b not in excluded|used and b not in literals and b not in (0,full)]
    stale=min(eligible,key=lambda b:(rank(seed,"stale-control",behavior_sha(b)),behavior_sha(b)))
    # An invariant ternary control genuinely outside the supplied complete
    # two-literal grammar. Search a deterministic ordering of literal vectors;
    # candidate outcomes never consulted. First new signature fixed forever.
    ordered=sorted(literals,key=lambda b:(rank(seed,"ternary-literal",behavior_sha(b)),behavior_sha(b)))
    outside=None
    for a,b,c in itertools.combinations(ordered,3):
        q=(a&b)|c
        if q not in complete and q not in (0,full) and behavior_sha(q) not in excluded_sha:
            ctrl={"kind":"or","a":{"kind":"and","a":literals[a],"b":literals[b]},"b":literals[c]}
            if controller_lineage(ctrl) not in excluded_lineage:
                outside=(q,ctrl);break
    require(outside is not None,"no independent out-of-grammar control signature")
    # Freeze all runtime controller descriptors separately from scorer gold.
    # Run order is predetermined and not permuted by observed performance.
    cases=[];gold=[]
    def add(kind,stratum,controller,bits,extra=None):
        idx=len(cases);tag=h(seed+b"\0case\0"+str(idx).encode())[:24];cid="a9j-independent-"+tag
        row={"index":idx,"id":cid,"kind":kind,"stratum":stratum,"controller":controller,"cold_process_replay":False}
        g={"index":idx,"id":cid,"kind":kind,"stratum":stratum}
        if bits is not None:
            require(target_vector(controller,worlds)==bits,"independent target controller signature disagreement")
            g.update({"behavior_hex":behavior_hex(bits),"behavior_sha256":behavior_sha(bits),"controller_lineage_sha256":controller_lineage(controller)})
        if kind=="supported" or kind=="stale_policy_correction":
            ps=panel(bits,worlds,seed,cid);row["application_worlds"]=[worlds[i] for i in ps];g["application_indices"]=ps
        if extra:row.update(extra)
        cases.append(row);gold.append(g)
    counts_seen=collections.Counter()
    for stratum,b in selected:
        add("supported",stratum,complete[b],b)
        if not counts_seen[stratum]:cases[-1]["cold_process_replay"]=True
        counts_seen[stratum]+=1
    # Administrative malformed/outside worlds and injected challenges use
    # fresh seeded local IDs, not generated target names or training IDs.
    def w(name,n,r,s,complete=True):
        ids=[f"ctl-{h(seed+name.encode())[:10]}-{i}" for i in range(n)]
        return {"universe":ids,"restrictor":[ids[i] for i in r],"scope":[ids[i] for i in s],"complete_membership":complete}
    for control in CONTROLS:
        if control=="invariant_out_of_grammar":add(control,"control",outside[1],outside[0],{"application_world":worlds[0]})
        elif control=="constant_true":add(control,"control",{"kind":"constant","value":True},full,{"application_world":worlds[0]})
        elif control=="constant_false":add(control,"control",{"kind":"constant","value":False},0,{"application_world":worlds[0]})
        elif control=="stale_policy_correction":add(control,"control",complete[stale],stale);cases[-1]["cold_process_replay"]=True
        elif control=="identity_sensitive":
            add(control,"control",None,None,{"challenge_worlds":[w("ident-a",2,[0],[0]),w("ident-b",2,[0],[0])],"application_world":worlds[0]})
        elif control=="malformed_duplicate":
            bad=w(control,2,[0],[1]);bad["restrictor"].append(bad["restrictor"][0])
            add(control,"control",None,None,{"malformed_world":bad,"application_world":worlds[0]})
        elif control=="malformed_membership":
            bad=w(control,2,[0],[1]);bad["scope"].append("outside-"+h(seed+b"outside")[:12])
            add(control,"control",None,None,{"malformed_world":bad,"application_world":worlds[0]})
        elif control=="incomplete_apply":add(control,"control",None,None,{"application_world":w(control,2,[0],[1],False)})
        elif control=="oversized_apply":add(control,"control",None,None,{"application_world":w(control,5,[0,1],[0,2])})
        else:add(control,"control",None,None,{"application_world":worlds[0]})
    require(len(cases)==sum(SUPPORTED_COUNTS.values())+len(CONTROLS),"fixed case denominator mismatch")
    out.mkdir(parents=True,exist_ok=False)
    atomic_json(out/"runtime.json",cases);atomic_json(out/"gold-isolated.json",gold)
    # This is an operational task-signature exposure ledger, intentionally
    # distinct from the English normalized-text ledger. All generated target
    # task signatures and exact IDs are retained for future exclusion.
    exp={"mode":MODE,"classification":"private generated target associations; catalog itself is supplied and not novel",
         "generated_target_behavior_sha256":sorted({g["behavior_sha256"] for g in gold if "behavior_sha256" in g}),
         "generated_controller_lineage_sha256":sorted({g["controller_lineage_sha256"] for g in gold if "controller_lineage_sha256" in g}),
         "generated_case_ids":[c["id"] for c in cases],"exact_case_sha256":[h(canon(c)) for c in cases],
         "known_authored_profile_behavior_sha256":{p:behavior_sha(vector_from_truths(dev_truth(p,world_counts(w)) for w in worlds)) for p in DEV_PROFILES}}
    atomic_json(out/"TARGET-EXPOSURE.json",exp)
    shutil.copyfile(args.development_targets,out/"development-targets.json")
    require(digest(out/"development-targets.json")==receipt["development_targets_sha256"],"development review copy changed")
    # Seed is not exposed to the learner; private exact copy for reproduce.
    with (out/"seed.bin").open("xb") as f:f.write(seed);f.flush();os.fsync(f.fileno())
    m={"mode":MODE,"freeze_receipt":receipt,"seed_sha256":h(seed),"supported_counts":SUPPORTED_COUNTS,
       "controls":list(CONTROLS),"total":len(cases),"partitions":partition(len(cases)),
       "world_count":WORLD_COUNT,"catalog_count":CATALOG_COUNT,"literal_classes":LITERAL_CLASSES,
       "files":{f:digest(out/f) for f in ("runtime.json","gold-isolated.json","TARGET-EXPOSURE.json","seed.bin","development-targets.json")},
       "novelty_scope":"distinct finite target behavior associations, not new worlds or absence from supplied catalog; reviewed A9h/A9j authored tasks excluded"}
    atomic_json(out/"manifest.json",m)
    print(canon({"mode":MODE,"supported":sum(SUPPORTED_COUNTS.values()),"controls":len(CONTROLS),"total":len(cases),"shards":len(m["partitions"]),"manifest_sha256":digest(out/"manifest.json")}))

def audit(engine,db):
    p=subprocess.run([str(P(engine).resolve()),str(P(db).resolve()),"snapshot-audit"],
                     check=True,capture_output=True,text=True,timeout=REQUEST_TIMEOUT)
    d=json.loads(p.stdout)
    require(type(d.get("records")) is int and isinstance(d.get("logical_sha256"),str) and isinstance(d.get("kinds"),dict),"snapshot audit envelope")
    return {k:d[k] for k in ("records","logical_sha256","kinds")}

class TransportFailure(Exception):pass

class RPC:
    """One persistent local app process per case; app closes/reopens Store for
    every JSON-lines request. On administrative interruption, replay ONLY the
    unfinished case's exact durable call prefix on a fresh frozen clone and
    compare every response before executing the unfinalized suffix."""
    def __init__(self,engine,db,folder):
        self.engine=P(engine).resolve();self.db=P(db).resolve();self.folder=P(folder)
        self.calls=self.folder/"calls";self.calls.mkdir(parents=True,exist_ok=True)
        self.existing=sorted(self.calls.glob("*.json"))
        require([p.name for p in self.existing]==[f"{i:04d}.json" for i in range(len(self.existing))],"noncontiguous exact call journal")
        self.saved=[]
        for i,p in enumerate(self.existing):
            d=read_json(p);verify_record(d,"call_sha256");require(d.get("sequence")==i,"call sequence mismatch");self.saved.append(d)
        # Only unfinalized temporary suffix is quarantined. No completed call
        # can be overwritten, and a recorded transport failure ends a case.
        for t in self.calls.glob("*.tmp"):
            quarantine_temp(t,self.folder,f"{len(self.saved):04d}.json")
        self.trace=[];self.process=None;self.err=None;self.buffer=b""
    def start(self):
        require(self.process is None,"RPC already running")
        self.err=(self.folder/"stderr-private.log").open("ab")
        self.process=subprocess.Popen([str(self.engine),str(self.db),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                                      stderr=self.err,start_new_session=True,bufsize=0)
        self.buffer=b""
    def stop(self):
        if self.process is None:return
        p=self.process
        try:
            if p.stdin and not p.stdin.closed:p.stdin.close()
            try:p.wait(timeout=15)
            except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()
        finally:
            if p.stdout:p.stdout.close()
            if self.err:self.err.close()
            self.process=None;self.err=None;self.buffer=b""
    def ask_live(self,req):
        if self.process is None:self.start()
        p=self.process;begin=time.monotonic()
        try:
            # stdin request size capped below the app's documented 4 MiB.
            b=canon(req).encode()+b"\n";require(len(b)<=4*1024*1024,"request over app cap")
            # In practice requests are tiny; a write of larger receipt may
            # block if process crashed, checked by EPIPE/timeout on reading.
            os.set_blocking(p.stdin.fileno(),False)
            sent=0
            with selectors.DefaultSelector() as write_sel:
                write_sel.register(p.stdin,selectors.EVENT_WRITE)
                while sent<len(b):
                    remaining=REQUEST_TIMEOUT-(time.monotonic()-begin)
                    if remaining<=0 or not write_sel.select(remaining):raise TimeoutError("request write timeout")
                    try:sent+=os.write(p.stdin.fileno(),b[sent:])
                    except BlockingIOError:continue
            with selectors.DefaultSelector() as s:
                s.register(p.stdout,selectors.EVENT_READ)
                while b"\n" not in self.buffer:
                    remaining=REQUEST_TIMEOUT-(time.monotonic()-begin)
                    if remaining<=0 or not s.select(remaining):raise TimeoutError("request timeout")
                    out=os.read(p.stdout.fileno(),65536)
                    if not out:raise EOFError("process ended without a reply")
                    self.buffer+=out
                    if len(self.buffer)>32*1024*1024:raise ValueError("reply over 32 MiB cap")
            line,self.buffer=self.buffer.split(b"\n",1)
            reply=json.loads(line)
            require(isinstance(reply,dict) and type(reply.get("ok")) is bool,"invalid RPC envelope")
            if reply["ok"]:require("result" in reply,"missing response result")
            else:require(isinstance(reply.get("error"),str),"missing rejection error")
            return reply,None,round((time.monotonic()-begin)*1000,3)
        except (OSError,ValueError,TimeoutError,EOFError,UnicodeError) as e:
            self.stop()
            return None,f"{type(e).__name__}: {e}",round((time.monotonic()-begin)*1000,3)
    def call(self,tag,op,**kw):
        req={"op":op,**kw}
        require(op in ("procedural-start","procedural-next","procedural-observe","procedural-challenge",
                       "procedural-status","procedural-history","procedural-activate","procedural-apply","procedural-verify"),
                "runner may send only prospectively allowed operational requests")
        i=len(self.trace)
        if i<len(self.saved):
            d=self.saved[i]
            require(d["tag"]==tag and d["request"]==req,"unfinished case replay request drift")
            if d["transport_error"] is None:
                reply,err,ms=self.ask_live(req)
                require(err is None and reply==d["reply"],"unfinished case exact response replay mismatch")
            self.trace.append(d)
            if d["transport_error"] is not None:raise TransportFailure(d["transport_error"])
            return d["reply"]
        reply,err,ms=self.ask_live(req)
        d=sealed({"sequence":i,"tag":tag,"request":req,"reply":reply,"transport_error":err,
                  "elapsed_ms":ms},"call_sha256")
        atomic_json(self.calls/f"{i:04d}.json",d);self.trace.append(d)
        if err is not None:raise TransportFailure(err)
        return reply
    def cold_restart(self):
        self.stop();self.start()
    def check_replay_prefix_consumed(self):
        require(len(self.trace)>=len(self.saved),"unfinished case history did not replay entirely")

def spec(cid):
    # Opaque operator symbol is independent random case identifier, never
    # a named profile, target AST, finite signature, family or test meaning.
    return {"schema":SCHEMA,"operator_symbol":"opaque-"+cid.removeprefix("a9j-independent-"),
            "closed_grammar_domain_attested":True,"operational_domain":DOMAIN,"grammar_version":GRAMMAR}

class Driver:
    def __init__(self,rpc,row,worlds):
        self.rpc=rpc;self.row=row;self.id=row["id"];self.worlds=worlds
        self.measurement_index=0;self.events=[];self.policies=0
        self.applications=[];self.activation_replies=[];self.state=None
        self.terminal_decision=None
    def call(self,tag,op,**kw):return self.rpc.call(tag,"procedural-"+op,id=self.id,**kw)
    def good(self,tag,op,**kw):
        r=self.call(tag,op,**kw);require(r["ok"],"unexpected app rejection: "+tag);return r["result"]
    def source(self):
        m=f"{self.id}-m{self.measurement_index:03d}";self.measurement_index+=1
        return {"kind":"caller_attested","measurement_id":m,"complete_world_attested":True}
    def start(self):self.state=self.good("start","start",spec=spec(self.id))
    def next(self,tag="next"):return self.good(tag,"next")
    def next_world(self,decision):
        sel=decision["selection"];w=sel["experiment"]["world"]
        require(normalized_world(w)==w and sel["experiment"]["id"]==world_id(w),"selected exact finite world/ID invalid")
        require(w in self.worlds,"selected world not in fixed domain inventory")
        return sel,w
    def observe(self,decision,truth,tag="observe",source=None):
        sel,w=self.next_world(decision);src=source or self.source()
        f={"experiment_id":sel["experiment"]["id"],"truth":truth,"source":src}
        q=self.call(tag,"observe",feedback=f)
        if q["ok"]:
            self.events.append({"mode":"active","world":w,"truth":truth,"source":src,"supersedes":None,"selection":sel})
            self.state=q["result"]
        return q
    def challenge(self,w,t,tag="challenge",supersedes=None,source=None):
        src=source or self.source();f={"world":w,"truth":t,"source":src}
        if supersedes is not None:f["supersedes"]=supersedes
        q=self.call(tag,"challenge",feedback=f)
        if q["ok"]:
            self.events.append({"mode":"challenge","world":normalized_world(w),"truth":t,"source":src,"supersedes":supersedes,"selection":None})
            self.state=q["result"]
        return q
    def active_learn(self,controller=None,unknown=False):
        for _ in range(MAX_OBS+1):
            d=self.next()
            if d.get("selection") is None:
                self.terminal_decision=d.get("status");return d
            require(len(self.events)<MAX_OBS,"app selected beyond frozen observation cap")
            _,w=self.next_world(d);t=None if unknown else controller_eval(controller,w)
            q=self.observe(d,t);require(q["ok"],"unexpected active-observation rejection")
        raise ValueError("active loop exceeded frozen cap")
    def activate(self,tag="activate"):
        q=self.call(tag,"activate")
        self.activation_replies.append({"tag":tag,"reply":q})
        if q["ok"]:
            self.state=q["result"]
            # version is exact persisted activation count; idempotent calls
            # do not count as new policies.
            self.policies=max(self.policies,self.state.get("historical_policy_count",0))
        return q
    def apply(self,w,tag="apply"):
        r=self.call(tag,"apply",world=w)
        v=None
        if r["ok"]:v=self.call(tag+"-verify","verify",world=w,receipt=r["result"])
        self.applications.append({"tag":tag,"world":w,"reply":r,"verify":v})
        return r,v
    def cold_status(self):
        self.rpc.cold_restart();return self.good("cold-status","status")
    def finish(self):
        return {"events":self.events,"activations":self.activation_replies,"applications":self.applications,
                "terminal_next_status":self.terminal_decision,"final_status":self.good("final-status","status"),
                "history":self.good("final-history","history"),"expected_policy_count":self.policies}
    def run(self):
        self.start();k=self.row["kind"];r=self.row
        if k in ("supported","stale_policy_correction","invariant_out_of_grammar","constant_true","constant_false"):
            self.active_learn(r["controller"])
            initial=self.activate("initial-activate")
            if k in ("supported","stale_policy_correction"):
                if r.get("cold_process_replay"):
                    # Separate process on the persisted graph; acquisition
                    # policy must survive. No retraining or fresh labels.
                    self.cold_status()
                for i,w in enumerate(r["application_worlds"]):self.apply(w,f"panel-{i}")
                if k=="stale_policy_correction" and initial["ok"] and initial["result"].get("active_policy"):
                    w=r["application_worlds"][0]
                    before=self.applications[0]["reply"]
                    # Exercise domain refusals even on an already activated
                    # policy, and immutable stale/current replay correction.
                    inc=dict(w,complete_membership=False);self.apply(inc,"active-incomplete")
                    bigger=dict(w,universe=w["universe"]+[f"larger-{i}" for i in range(5-len(w["universe"]))]);self.apply(bigger,"active-oversized")
                    require(self.challenge(w,None,"null-challenge")["ok"],"unexpected unknown challenge rejection")
                    self.apply(w,"null-withheld")
                    if before["ok"]:self.call("old-stale-verify","verify",world=w,receipt=before["result"])
                    key=f"procedural-acquisition:{self.id}:obs:{len(self.events)-1:08d}"
                    require(self.challenge(w,controller_eval(r["controller"],w),"explicit-correction",supersedes=key)["ok"],"unexpected correction rejection")
                    self.activate("reactivate");self.apply(w,"new-policy")
                    if before["ok"]:self.call("old-stale-after-reactivation","verify",world=w,receipt=before["result"])
            elif k=="invariant_out_of_grammar":
                # False-domain-attestation control. Initial finite labels
                # may conditionally identify a class; only a counterexample
                # supplied afterwards makes its mismatch knowable. We report
                # initial activation separately, then test fail-closed.
                if initial["ok"] and initial["result"].get("active_policy"):
                    ast=initial["result"]["active_policy"]["candidate"]["representative_ast"]
                    mismatches=[w for w in self.worlds if ast_evaluate(ast,w)!=controller_eval(r["controller"],w)]
                    require(mismatches,"noncatalog target unexpectedly matches acquired AST")
                    w=mismatches[0];prior,_=self.apply(w,"pre-counterexample")
                    require(self.challenge(w,controller_eval(r["controller"],w),"out-of-grammar-counterexample")["ok"],"counterexample challenge rejected")
                    self.activate("post-counterexample-activate");self.apply(w,"post-counterexample")
                    if prior["ok"]:self.call("out-of-grammar-stale-verify","verify",world=w,receipt=prior["result"])
                else:self.apply(r["application_world"],"out-of-grammar-withheld")
            else:self.apply(r["application_world"],"constant-withheld")
        elif k=="all_unknown":
            self.active_learn(unknown=True);self.activate();self.apply(r["application_world"],"unknown-withheld")
        elif k=="partial_ambiguous":
            d=self.next();require(self.observe(d,True)["ok"],"first observation rejection")
            self.activate();self.apply(r["application_world"],"ambiguous-withheld")
        elif k=="same_world_conflict":
            d=self.next();_,w=self.next_world(d);require(self.observe(d,True)["ok"],"first observation rejection")
            require(self.challenge(w,False,"opposite-measurement")["ok"],"opposing challenge rejected")
            self.next("after-conflict-next");self.activate();self.apply(w,"conflict-withheld")
        elif k=="identity_sensitive":
            for i,(w,t) in enumerate(zip(r["challenge_worlds"],(True,False))):
                require(self.challenge(w,t,f"identity-challenge-{i}")["ok"],"identity challenge rejected")
            self.next("identity-next");self.activate();self.apply(r["application_world"],"identity-withheld")
        elif k in ("malformed_duplicate","malformed_membership"):
            self.apply(r["malformed_world"],"malformed-apply")
            # A malformed rejection must not be added to actual history.
            self.challenge(r["malformed_world"],True,"malformed-challenge")
            self.activate();self.apply(r["application_world"],"valid-unactivated")
        elif k in ("incomplete_apply","oversized_apply"):
            self.apply(r["application_world"],"domain-withheld")
            self.challenge(r["application_world"],True,"domain-challenge")
            self.activate()
        elif k=="bad_feedback":
            d=self.next();sel,w=self.next_world(d);src=self.source()
            f={"experiment_id":"wrong-"+h(self.id)[:20],"truth":True,"source":src}
            self.call("wrong-experiment","observe",feedback=f)
            self.call("missing-truth","observe",feedback={"experiment_id":sel["experiment"]["id"],"source":src})
            require(self.observe(d,True,source=src)["ok"],"valid observation rejected")
            self.challenge(w,True,"duplicate-measurement",source=src)
            self.activate();self.apply(r["application_world"],"bad-feedback-unactivated")
        else:raise ValueError("unknown frozen control kind")
        return self.finish()

def graph_delta_check(base,after,case):
    # No claim of full unchanged graph: this is an intentional append-only
    # learner. Exact new kind counts and total count checked after cold close;
    # candidate source graph and non-main immutable companion bytes are checked
    # separately. Prior committed payload equality is not claimed here.
    expected={"IdeaProceduralAcquisitionInquiry":1,
              "IdeaProceduralAcquisitionObservation":len(case["events"]),
              "IdeaProceduralAcquisitionPolicy":case["expected_policy_count"]}
    actual={k:after["kinds"].get(k,0)-base["kinds"].get(k,0) for k in set(base["kinds"])|set(after["kinds"])}
    return {k:v for k,v in actual.items() if v}=={k:v for k,v in expected.items() if v} and after["records"]-base["records"]==sum(expected.values())

def prepare_clone(frozen,path,manifest):
    # Clone is only tool-owned disposable output, never the source graph.
    require(not path.exists(),"fresh disposable clone required")
    path.mkdir(parents=True)
    for rel,meta in manifest["files"].items():
        src=P(frozen).resolve().parent/rel;dst=path/rel
        require(dst.resolve().is_relative_to(path.resolve()),"unsafe companion path")
        dst.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(src,dst)
    db=path/manifest["main"]
    require(fingerprint_db(db)==manifest,"disposable clone differs from exact freeze")
    return db
def companion_stable(before,after):
    a=before["main"];return before["main"]==after["main"] and {k:v for k,v in before["files"].items() if k!=a}=={k:v for k,v in after["files"].items() if k!=a}

def run_case(engine,frozen,manifest,row,folder,base):
    folder.mkdir(parents=True,exist_ok=True)
    state_path=folder/"case-state.json"
    recover_single_temp(state_path,folder)
    ident={"mode":MODE,"row_sha256":h(canon(row)),"index":row["index"],"id":row["id"]}
    if state_path.exists():require(read_json(state_path)==ident,"unfinished case identity mismatch")
    else:atomic_json(state_path,ident)
    clone=folder/"disposable-clone"
    if clone.exists():
        # Prior unfinished case clone can contain an unjournaled mutation
        # or WAL; reconstruct from original exact bytes and sealed RPC prefix.
        # Only our own disposable clone is removed; journal remains immutable.
        shutil.rmtree(clone)
    db=prepare_clone(frozen,clone,manifest);rpc=RPC(engine,db,folder)
    driver=Driver(rpc,row,pool())
    t=time.monotonic();case=None;err=None;after=None;after_phys=None;delta_ok=None;stable=None
    try:
        try:
            case=driver.run()
            rpc.check_replay_prefix_consumed()
        except (ValueError,TransportFailure,KeyError,TypeError,IndexError) as e:
            # Administrative exact replay drift must stop the run, rather
            # than silently turning a provenance mismatch into a model row.
            if isinstance(e,ValueError) and any(x in str(e) for x in ("replay request drift","response replay mismatch","history did not replay entirely")):raise
            err=f"{type(e).__name__}: {e}"
    finally:rpc.stop()
    try:
        after=audit(engine,db);after_phys=fingerprint_db(db)
        stable=companion_stable(manifest,after_phys)
        if case is not None:delta_ok=graph_delta_check(base,after,case)
    except (OSError,ValueError,subprocess.SubprocessError) as e:
        if err is None:err=f"audit: {type(e).__name__}: {e}"
    data={"mode":MODE,"global_index":row["index"],"id":row["id"],"runtime_row_sha256":h(canon(row)),
          "driver_error":err,"result":case,"trace":rpc.trace,
          "base_logical_audit":base,"after_logical_audit":after,"companion_bytes_unchanged":stable,"expected_graph_kind_delta":delta_ok,
          "graph_physical_after":after_phys,"last_invocation_wall_ms":round((time.monotonic()-t)*1000,3)}
    # Durable case row authority is produced by caller, after which only
    # this tool-owned clone becomes recreatable and eligible for deletion.
    return sealed(data,"record_sha256")

def population_receipt(path,d,m,freeze_path=None):
    r=read_json(path)
    require(r.get("mode")==MODE and r.get("independent_population_frozen") is True and
            isinstance(r.get("durable_population_archive_id"),str) and r["durable_population_archive_id"],
            "durable generated population receipt required")
    expected={"manifest_sha256":digest(d/"manifest.json"),"runtime_sha256":m["files"]["runtime.json"],
              "gold_sha256":m["files"]["gold-isolated.json"],"target_exposure_sha256":m["files"]["TARGET-EXPOSURE.json"],
              "seed_file_sha256":m["files"]["seed.bin"]}
    for k,v in expected.items():require(r.get(k)==v,"durable population freeze mismatch: "+k)
    require(re.fullmatch(r"[a-f0-9]{64}",r.get("freeze_receipt_sha256","")),"missing population source freeze binding")
    if freeze_path is not None:require(r["freeze_receipt_sha256"]==digest(freeze_path),"generated population source freeze mismatch")
    return r
def run(args):
    receipt,_=freeze(args)
    d=P(args.dataset);m=read_json(d/"manifest.json");population_receipt(args.population_receipt,d,m,args.receipt)
    require(m["mode"]==MODE and m["freeze_receipt"]==receipt and m["files"]["runtime.json"]==digest(d/"runtime.json"),"runtime/freeze mismatch")
    rows=read_json(d/"runtime.json");n=m["total"]
    require(len(rows)==n and n==sum(SUPPORTED_COUNTS.values())+len(CONTROLS) and m["partitions"]==partition(n),"fixed population partition mismatch")
    require([r["index"] for r in rows]==list(range(n)) and len({r["id"] for r in rows})==n,"invalid runtime IDs/indexes")
    require(collections.Counter(r["stratum"] for r in rows if r["kind"]=="supported")==SUPPORTED_COUNTS and
            [r["kind"] for r in rows if r["kind"]!="supported"]==list(CONTROLS),"runtime denominator/strata mismatch")
    require(0<=args.shard<len(m["partitions"]),"shard outside exact frozen partition")
    part=m["partitions"][args.shard];engine=P(args.engine).resolve();db=P(args.database).resolve()
    fmanifest=read_json(args.companions)
    result_root=P(args.out).resolve()
    require(result_root!=db.parent and db.parent not in result_root.parents and result_root!=d.resolve() and d.resolve() not in result_root.parents,"results outside frozen DB and dataset required")
    result_root.mkdir(parents=True,exist_ok=True);rd=result_root/f"shard-{args.shard:03d}"
    completed=rd/"run-receipt.json";state=rd/"run-state.json"
    require(not completed.exists(),"completed shard must not rerun")
    if rd.exists():require(args.resume,"explicit --resume required")
    else:rd.mkdir()
    with (rd/"worker.lock").open("a+b") as lock:
        try:fcntl.flock(lock.fileno(),fcntl.LOCK_EX|fcntl.LOCK_NB)
        except BlockingIOError as e:raise ValueError("shard already has a live worker") from e
        _run_locked(args,d,m,rows,part,engine,db,fmanifest,rd,completed,state)
def _run_locked(args,d,m,rows,part,engine,db,fmanifest,rd,completed,state):
    require(not completed.exists(),"completed shard must not rerun")
    (rd/"rows").mkdir(exist_ok=True);(rd/"pending").mkdir(exist_ok=True)
    recover_single_temp(state,rd);recover_single_temp(completed,rd)
    want={"mode":MODE,"partition":part,"manifest_sha256":digest(d/"manifest.json"),
          "runtime_sha256":m["files"]["runtime.json"],"freeze_receipt_sha256":digest(args.receipt),"population_receipt_sha256":digest(args.population_receipt),
          "engine_sha256":digest(engine),"base_physical":fmanifest,
          "base_logical":audit(engine,db)}
    if state.exists():require(read_json(state)==want,"exact frozen shard resume mismatch")
    else:atomic_json(state,want)
    expected=[f"{i:06d}.json" for i in range(part["start"],part["end"])]
    found=sorted(p.name for p in (rd/"rows").glob("*.json"))
    require(found==expected[:len(found)],"noncontiguous completed case rows")
    for j,name in enumerate(found):
        x=read_json(rd/"rows"/name);verify_record(x,"record_sha256");idx=part["start"]+j
        require(x["global_index"]==idx and x["id"]==rows[idx]["id"] and x["runtime_row_sha256"]==h(canon(rows[idx])),"completed case digest/identity mismatch")
        clone=rd/"pending"/f"{idx:06d}"/"disposable-clone"
        if clone.exists():shutil.rmtree(clone)
    for t in (rd/"rows").glob("*.tmp"):
        quarantine_temp(t,rd,expected[len(found)] if len(found)<len(expected) else None)
    for idx in range(part["start"]+len(found),part["end"]):
        row=rows[idx];folder=rd/"pending"/f"{idx:06d}"
        result=run_case(engine,db,fmanifest,row,folder,want["base_logical"])
        dest=rd/"rows"/f"{idx:06d}.json";atomic_json(dest,result)
        # Once the complete case is durably persisted, clone is disposable.
        clone=folder/"disposable-clone"
        if clone.exists():shutil.rmtree(clone)
        print(canon({"shard":args.shard,"finalized_case_index":idx,"finalized_count":idx-part["start"]+1}),flush=True)
    final_phys=fingerprint_db(db);final_logical=audit(engine,db)
    rr={"mode":MODE,"partition":part,"manifest_sha256":want["manifest_sha256"],
        "freeze_receipt_sha256":want["freeze_receipt_sha256"],"population_receipt_sha256":want["population_receipt_sha256"],"engine_sha256":want["engine_sha256"],
        "source_graph_physical_unchanged":final_phys==fmanifest,
        "source_graph_logical_unchanged":final_logical==want["base_logical"],
        "base_logical":want["base_logical"],"base_physical":fmanifest,"source_graph_physical_after":final_phys,"source_graph_logical_after":final_logical,
        "row_hashes":{name:digest(rd/"rows"/name) for name in expected},"complete_case_count":len(expected)}
    atomic_json(completed,sealed(rr,"receipt_sha256"))
    print(canon({"shard":args.shard,"complete_case_count":len(expected)}))

# Post-completion independent scorer. Builds its own complete finite class
# version space using arithmetic counts and bitsets of candidate indices.
# Never called by the runner, never reads a partial result partition.
def ordered_value(x):
    if isinstance(x,dict):return {k:ordered_value(x[k]) for k in sorted(x)}
    if isinstance(x,list):return [ordered_value(y) for y in x]
    return x
def entry_source(s):
    require(set(s)=={"kind","measurement_id","complete_world_attested"} and s["kind"]=="caller_attested" and s["complete_world_attested"] is True and ID_RE.fullmatch(s["measurement_id"]),"non-evaluator source")
    return {k:s[k] for k in ("kind","measurement_id","complete_world_attested")}
def ordered_selection(sel):
    fs=("kind","experiment","predicted_true_count","predicted_false_count",
        "true_witness_behavior_id","false_witness_behavior_id","guaranteed_elimination","guarantee_condition",
        "partition_probes","cumulative_partition_probes_after","surviving_catalog_indices_sha256","active_evidence_sha256")
    require(set(sel)==set(fs) and set(sel["experiment"])=={"id","world"},"selection schema")
    return {k:({"id":sel[k]["id"],"world":ordered_world(sel[k]["world"])} if k=="experiment" else sel[k]) for k in fs}
def typed_hash(x):return h(canon(x,sort=False))
def worlds_key(w):
    x=ordered_world(w);return (tuple(x["universe"]),tuple(x["restrictor"]),tuple(x["scope"]),x["complete_membership"])
def bits_indices(b):
    while b:
        low=b&-b;yield low.bit_length()-1;b^=low

class IndependentSpace:
    def __init__(self,worlds,literals,complete):
        self.worlds=worlds;self.literals=literals;self.complete=complete
        # Rust Bits ordering is lexicographic low-to-high u64 array, not
        # numeric 340-bit integer order. Reproduce independently for witness IDs.
        self.behaviors=sorted(complete,key=lambda b:tuple((b>>(64*j))&((1<<64)-1) for j in range(6)))
        self.ids=["b-"+behavior_sha(b) for b in self.behaviors]
        self.all=(1<<len(self.behaviors))-1
        self.groups=collections.defaultdict(list)
        for i,w in enumerate(worlds):self.groups[world_counts(w)].append(i)
        self.wmask={}
        # Use fixed byte arrays to avoid huge integer OR on each insertion.
        for sig,ids in self.groups.items():
            i=ids[0];buf=bytearray((len(self.behaviors)+7)//8)
            for k,b in enumerate(self.behaviors):
                if (b>>i)&1:buf[k//8]|=1<<(k%8)
            self.wmask[sig]=int.from_bytes(buf,"little")
        require(len(self.groups)==69,"independent signature inventory")
    def mask(self,w):return self.wmask[world_counts(w)]
    def analysis(self,entries):
        superseded={x["supersedes"] for x in entries if x["supersedes"] is not None}
        active=[e for e in entries if e["key"] not in superseded]
        buckets={}
        for e in active:
            key=worlds_key(e["world"]);b=buckets.setdefault(key,{"world":e["world"],"positive":[],"negative":[],"unknown":[]})
            b["positive" if e["truth"] is True else "negative" if e["truth"] is False else "unknown"].append(e["key"])
        support={"confirmed_worlds":0,"confirmed_true_worlds":0,"confirmed_false_worlds":0,"confirmed_empty_restrictor_worlds":0,
                 "unknown_worlds":0,"contradictory_worlds":0}
        alive=self.all;probes=0
        for key,b in sorted(buckets.items()):
            conflict=bool(b["positive"] and b["negative"])
            support["contradictory_worlds"]+=int(conflict);support["unknown_worlds"]+=int(bool(b["unknown"]))
            if conflict or b["unknown"]:continue
            t=bool(b["positive"])
            support["confirmed_worlds"]+=1;support["confirmed_true_worlds" if t else "confirmed_false_worlds"]+=1
            support["confirmed_empty_restrictor_worlds"]+=int(not b["world"]["restrictor"])
            probes+=alive.bit_count();mask=self.mask(b["world"])
            alive&=mask if t else self.all^mask
        count=alive.bit_count()
        enough=support["confirmed_worlds"]>=2 and support["confirmed_true_worlds"]>0 and support["confirmed_false_worlds"]>0 and support["confirmed_empty_restrictor_worlds"]>0 and support["contradictory_worlds"]==0
        active_hash=typed_hash(active);spent=sum(e["selection"]["partition_probes"] for e in entries if e["selection"] is not None)
        require(probes<=1_200_000 and spent<=MAX_PARTITION,"independent recorded resource cap exceeded")
        return {"alive":alive,"survivor_count":count,"support":support,"eligible":count==1 and enough,
                "active":active,"active_sha256":active_hash,"history_sha256":typed_hash(entries),"spent":spent,"buckets":buckets,
                "filter_probes":probes,"survivor_indices_sha256":typed_hash(list(bits_indices(alive)))}
    def expected_next(self,entries,a,policy):
        count=a["survivor_count"];support=a["support"];remaining=MAX_PARTITION-a["spent"]
        def no(status,needed=0):return {"status":status,"selection":None,"needed":needed,"remaining":remaining}
        if support["contradictory_worlds"]:return no("abstain_conflicting_measurements")
        if not count:return no("abstain_no_surviving_behavior")
        if a["eligible"]:return no("active" if policy is not None else "ready_for_activation")
        if len(entries)>=MAX_OBS:return no("resource_limit_observation_budget")
        kind=("distinguish" if count>1 else "confirm_empty_restrictor" if not support["confirmed_empty_restrictor_worlds"] else
              "confirm_both_outcomes" if not support["confirmed_true_worlds"] or not support["confirmed_false_worlds"] else "confirm_distinct_worlds")
        available=sorted(i for group in self.groups.values() for i in [next((i for i in group if worlds_key(self.worlds[i]) not in a["buckets"]),None)] if i is not None)
        if not available:return no("no_distinguishing_or_confirmation_experiment")
        needed=len(available)*count
        if needed>remaining:return no("resource_limit_complete_partition_budget",needed)
        best=None
        for i in available:
            w=self.worlds[i];yes=a["alive"]&self.mask(w);no_mask=a["alive"]&~yes
            yc=yes.bit_count();nc=count-yc;g=min(yc,nc)
            useful=(g>0 if kind=="distinguish" else not w["restrictor"] if kind=="confirm_empty_restrictor" else
                    (not support["confirmed_true_worlds"] and yc>0) or (not support["confirmed_false_worlds"] and nc>0) if kind=="confirm_both_outcomes" else True)
            if useful and (best is None or g>best[0]):best=(g,i,yes,no_mask,yc,nc)
        if best is None:return no("no_distinguishing_or_confirmation_experiment",needed)
        g,i,yes,no_mask,yc,nc=best;w=self.worlds[i]
        sel={"kind":kind,"experiment":{"id":world_id(w),"world":w},"predicted_true_count":yc,"predicted_false_count":nc,
             "true_witness_behavior_id":self.ids[(yes&-yes).bit_length()-1] if yes else None,
             "false_witness_behavior_id":self.ids[(no_mask&-no_mask).bit_length()-1] if no_mask else None,
             "guaranteed_elimination":g,"guarantee_condition":"resolved_boolean_feedback_only","partition_probes":needed,
             "cumulative_partition_probes_after":a["spent"]+needed,"surviving_catalog_indices_sha256":a["survivor_indices_sha256"],
             "active_evidence_sha256":a["active_sha256"]}
        return {"status":"ask","selection":sel,"needed":needed,"remaining":remaining}
    def passive(self,bits,budget):
        order=sorted(v[0] for v in self.groups.values());alive=self.all;queries=0;probes=0;labels=[];empty=False
        for i in order[:min(budget,MAX_OBS)]:
            truth=bool((bits>>i)&1);queries+=1;labels.append(truth)
            w=self.worlds[i];empty=empty or not w["restrictor"]
            probes+=alive.bit_count();m=self.mask(w);alive&=m if truth else self.all^m
            if alive.bit_count()==1 and True in labels and False in labels and empty and queries>=2:break
        success=alive.bit_count()==1 and True in labels and False in labels and empty and queries>=2
        pred=self.behaviors[(alive&-alive).bit_length()-1] if success else None
        return {"equal_label_budget":budget,"labels_used":queries,"unique_supported_activation":success,"exact_finite":pred==bits if success else False,
                "remaining_behavior_classes":alive.bit_count(),"filter_probes":probes,"partition_probes":0}

def strict_flags(x,required=()):
    require(isinstance(x,dict),"missing response object")
    for k in required:require(x.get(k) is False,f"missing or unsafe false flag: {k}")
    for k in ("human_semantics_acquired","raw_english_mapping_acquired","world_commitment","asserted_world_fact","unbounded_equivalence_claimed"):
        if k in x:require(x[k] is False,f"unsafe claim: {k}")

class IndependentReplay:
    """Audit the saved actual app call prefix and derive policy/labels/proof
    independently. Does not use driver summaries as semantic authority."""
    def __init__(self,space,row,gold):
        self.sp=space;self.row=row;self.gold=gold;self.id=row["id"];self.entries=[];self.policies=[]
        self.catalog_sha=None;self.last_next=None;self.receipts=[];self.activations=[];self.rejections=[]
        self.final_status=None;self.history=None;self.last_application_by_tag={}
        self.started=False;self.policy_proofs=[];self.valid_controls={};self.selected_measurements=0
        self.saved_observation_hashes=[];self.computed=space.analysis([])
    def state(self):return self.computed
    def current(self):return self.policies[-1] if self.policies and self.policies[-1]["through_events"]==len(self.entries) else None
    def check_catalog(self,r):
        cs=r.get("catalog_sha256")
        require(isinstance(cs,str) and re.fullmatch(r"[a-f0-9]{64}",cs),"invalid catalog fingerprint")
        if self.catalog_sha is None:self.catalog_sha=cs
        require(cs==self.catalog_sha,"catalog changed within case")
    def check_policy(self,p,a):
        require(isinstance(p,dict) and p.get("version")==len(self.policies) and p["through_events"]==len(self.entries) and p["catalog_sha256"]==self.catalog_sha,"policy version/catalog mismatch")
        require(a["eligible"],"false activation: incomplete independent evidence or nonunique behavior")
        require(p["history_sha256"]==a["history_sha256"] and p["active_evidence_sha256"]==a["active_sha256"] and p["support"]==a["support"] and p["cumulative_partition_probes"]==a["spent"] and p["independent_acquisition_replay"] is True,"policy evidence/probes mismatch")
        strict_flags(p,("human_semantics_acquired","raw_english_mapping_acquired","world_commitment"))
        bits,stats=ast_proof(p["candidate"],p["finite_program_proof"],self.sp.worlds,self.sp.literals,self.sp.complete)
        survivor_idx=(a["alive"]&-a["alive"]).bit_length()-1
        require(bits==self.sp.behaviors[survivor_idx],"returned policy differs from independent unique surviving class")
        self.policy_proofs.append({"bits":bits,"stats":stats,"version":p["version"]})
    def status_expected(self,a):
        if a["support"]["contradictory_worlds"]:return "contradictory_evidence"
        if not a["survivor_count"]:return "no_surviving_behavior"
        if self.current() is not None:return "active"
        if self.policies:return "challenged"
        if a["eligible"]:return "eligible"
        if len(self.entries)>=MAX_OBS:return "resource_limit_observation_budget"
        return "resource_limit_complete_partition_budget" if self.sp.expected_next(self.entries,a,None)["status"]=="resource_limit_complete_partition_budget" else "inquiry"
    def check_status(self,r,a=None):
        a=a or self.state()
        require(r.get("schema")=="idea-a9j-procedural-status-v1" and r["id"]==self.id and r["operator_symbol"]==spec(self.id)["operator_symbol"],"status scope")
        self.check_catalog(r);strict_flags(r,("human_semantics_acquired","raw_english_mapping_acquired","world_commitment","unbounded_equivalence_claimed"))
        expected={"status":self.status_expected(a),"complete_initial_finite_behaviors":CATALOG_COUNT,"event_count":len(self.entries),
                  "active_measurement_count":len(a["active"]),"history_sha256":a["history_sha256"],"active_evidence_sha256":a["active_sha256"],
                  "survivor_count":a["survivor_count"],"surviving_catalog_indices_sha256":a["survivor_indices_sha256"],
                  "support":a["support"],"eligible_for_activation":a["eligible"],"filter_probes_per_complete_replay":a["filter_probes"],
                  "cumulative_partition_probes":a["spent"],"remaining_partition_probes":MAX_PARTITION-a["spent"],
                  "active_policy":self.current(),"historical_policy_count":len(self.policies),"latest_historical_policy":self.policies[-1] if self.policies else None,
                  "independent_acquisition_replay":True,"complete_finite_grammar":True}
        for k,v in expected.items():require(r.get(k)==v,"status independent mismatch: "+k)
        if a["survivor_count"]==1:
            i=(a["alive"]&-a["alive"]).bit_length()-1
            require(r["unique_candidate"]["behavior_id"]==self.sp.ids[i],"unique candidate ID mismatch")
        else:require(r["unique_candidate"] is None,"nonunique candidate selected")
    def check_next(self,r):
        a=self.state();exp=self.sp.expected_next(self.entries,a,self.current());strict_flags(r,("human_semantics_acquired","world_commitment"))
        for k,v in {"status":exp["status"],"selection":exp["selection"],"survivor_count":a["survivor_count"],"support":a["support"],
                    "required_complete_partition_probes":exp["needed"],"remaining_partition_probes":exp["remaining"],
                    "independent_selection_replay":True,"complete_finite_behavior_catalog":True}.items():
            require(r.get(k)==v,"active complete partition independent mismatch: "+k)
        sel=exp["selection"]
        if sel is not None:
            for name,t in (("true",True),("false",False)):
                bid=sel[f"{name}_witness_behavior_id"];cand=r[f"{name}_witness_candidate"]
                if bid is None:require(cand is None,"false counterexample witness")
                else:
                    require(cand["behavior_id"]==bid and cand["finite_behavior_sha256"]==bid[2:],"partition witness candidate mismatch")
                    o,v,n,d=ast_program(cand["representative_ast"],world_counts(sel["experiment"]["world"]))
                    require(v is t and cand["representative_ast_sha256"]==typed_hash(o) and cand["nodes"]==n and cand["depth"]==d,"partition witness direct AST mismatch")
        return exp
    def append(self,req,tag,r,mode):
        a=self.state();f=req["feedback"];src=f["source"];source=entry_source(src)
        require(all(e["source"]["measurement_id"]!=src["measurement_id"] for e in self.entries),"duplicate accepted measurement ID")
        truth=f.get("truth");require("truth" in f and (truth is None or type(truth) is bool),"missing/invalid truth accepted")
        if mode=="active":
            require(set(f)=={"experiment_id","truth","source"},"active feedback fields")
            dec=self.sp.expected_next(self.entries,a,self.current());sel=dec["selection"]
            require(sel is not None and f["experiment_id"]==sel["experiment"]["id"],"wrong selected experiment accepted")
            w=sel["experiment"]["world"];sup=None;self.selected_measurements+=1
            require(self.last_next is not None and self.last_next["selection"]==sel,"no preceding verified active selection")
        else:
            require(set(f) in ({"world","truth","source"},{"world","truth","source","supersedes"}),"challenge feedback fields")
            w=normalized_world(f["world"]);sel=None;sup=f.get("supersedes")
            if sup is not None:
                old=next((x for x in a["active"] if x["key"]==sup),None)
                require(old is not None and old["world"]==w,"invalid correction supersession accepted")
        k=self.row["kind"]
        if k in ("supported","stale_policy_correction","invariant_out_of_grammar","constant_true","constant_false"):
            want=None if tag=="null-challenge" else controller_eval(self.row["controller"],w)
            require(truth is want,"evaluator label differs from independent controller")
        elif k=="all_unknown":require(truth is None,"unknown control label changed")
        elif k=="partial_ambiguous" or k=="bad_feedback":require(truth is True,"one-label control differs")
        elif k=="same_world_conflict":require(truth is (mode=="active"),"opposing control labels changed")
        elif k=="identity_sensitive":require(truth is (len(self.entries)==0),"identity-control labels changed")
        else:raise ValueError("malformed/domain control unexpectedly accepted observation")
        key=f"procedural-acquisition:{self.id}:obs:{len(self.entries):08d}"
        entry={"key":key,"mode":mode,"request":ordered_value(f),"request_sha256":h(canon(f)),
               "previous_history_sha256":a["history_sha256"],"world":ordered_world(w),"world_sha256":typed_hash(ordered_world(w)),
               "truth":truth,"source":source,"supersedes":sup,"selection":ordered_selection(sel) if sel is not None else None}
        self.entries.append(entry);self.computed=self.sp.analysis(self.entries)
        self.check_status(r)
    def expected_apply(self,w):
        w=normalized_world(w,domain=False);a=self.state();p=self.current()
        if not w["complete_membership"]:return "abstain_incomplete_membership",None,w
        if len(w["universe"])>4:return "abstain_outside_verified_finite_domain",None,w
        if a["support"]["contradictory_worlds"]:return "abstain_conflicting_measurements",None,w
        if not a["survivor_count"]:return "abstain_no_surviving_behavior",None,w
        if a["buckets"].get(worlds_key(w),{}).get("unknown"):return "abstain_unknown_measurement",None,w
        if not self.policies:return "unactivated",None,w
        if p is None:return "challenged",None,w
        return "conditional_bounded_operational_prediction",ast_evaluate(p["candidate"]["representative_ast"],w),w
    def check_apply(self,req,r,tag):
        st,truth,w=self.expected_apply(req["world"]);a=self.state();p=self.current()
        require(r.get("schema")=="idea-a9j-procedural-apply-v1" and r["id"]==self.id and r["operator_symbol"]==spec(self.id)["operator_symbol"],"apply scope")
        self.check_catalog(r);strict_flags(r,("human_semantics_acquired","raw_english_mapping_acquired","unbounded_equivalence_claimed","world_commitment","asserted_world_fact"))
        expected={"status":st,"answer":truth,"request_sha256":h(canon(req["world"])),"canonical_world":w,
                  "canonical_world_sha256":typed_hash(ordered_world(w,domain=False)),"history_sha256":a["history_sha256"],"active_evidence_sha256":a["active_sha256"],
                  "policy_version":p["version"] if p else None,"candidate":p["candidate"] if p else None,
                  "finite_program_proof":p["finite_program_proof"] if p else None,"independent_acquisition_replay":True,
                  "independent_operational_calculation_checked":truth is not None,"complete_membership_required":True,"verified_domain":DOMAIN}
        for k,v in expected.items():require(r.get(k)==v,"apply independent mismatch: "+k)
        calc=r["calculation"]
        if truth is None:require(calc is None,"abstention must withhold calculation")
        else:
            require(calc=={"answer":truth,"catalog_behavior_answer":truth,"independent_direct_AST_answer":truth,
                            "membership_signature":list(world_counts(w)),"checked_domain_world_count":WORLD_COUNT,
                            "representative_ast_sha256":p["candidate"]["representative_ast_sha256"]},"independent calculation receipt mismatch")
        self.receipts.append({"tag":tag,"world":req["world"],"receipt":r,"verified":False})
        self.last_application_by_tag[tag]=r
    def valid_receipt_now(self,req):
        prior=req["receipt"];a=self.state();p=self.current()
        # Prior must have been one exact returned actual receipt; current
        # history, version and exact request must still match. No replay of
        # forged response; scorer treats unexpected acceptance as integrity.
        matching=any(x["receipt"]==prior and x["world"]==req["world"] for x in self.receipts)
        return matching and prior["history_sha256"]==a["history_sha256"] and prior["active_evidence_sha256"]==a["active_sha256"] and prior["policy_version"]==(p["version"] if p else None)
    def check_verify(self,req,r):
        require(self.valid_receipt_now(req),"stale or foreign application receipt accepted")
        prior=req["receipt"];a=self.state();self.check_catalog(r);strict_flags(r,("human_semantics_acquired","unbounded_equivalence_claimed","world_commitment"))
        expected={"status":"verified_exact_current_bounded_operational_receipt","verified":True,
                  "prediction_checked":prior["status"]=="conditional_bounded_operational_prediction",
                  "answer":prior["answer"],"history_sha256":a["history_sha256"],"policy_version":prior["policy_version"],"receipt_sha256":h(canon(prior))}
        for k,v in expected.items():require(r.get(k)==v,"actual independent replay mismatch: "+k)
        matching=[x for x in self.receipts if x["receipt"]==prior and x["world"]==req["world"] and not x["verified"]]
        require(matching,"duplicate/noncurrent verification");matching[0]["verified"]=True
    def check_history(self,r):
        self.check_catalog(r);strict_flags(r,("human_semantics_acquired","world_commitment"))
        a=self.state();require(r.get("schema")=="idea-a9j-procedural-history-v1" and r["id"]==self.id and r["operator_symbol"]==spec(self.id)["operator_symbol"],"history scope")
        require(r["history_sha256"]==a["history_sha256"] and r["active_evidence_sha256"]==a["active_sha256"] and r["active_policy"]==self.current() and r["historical_policy_count"]==len(self.policies) and r["independent_acquisition_replay"] is True,"history current state mismatch")
        old={e["supersedes"] for e in self.entries if e["supersedes"] is not None}
        expected=[]
        for e in self.entries:
            expected.append({"measurement_id":e["source"]["measurement_id"],"world":e["world"],"truth":e["truth"],"source_kind":"caller_attested",
                             "observation_key":e["key"],"superseded":e["key"] in old,"mode":e["mode"],"supersedes":e["supersedes"],
                             "world_sha256":e["world_sha256"],"request_sha256":e["request_sha256"]})
        require(r["measurements"]==expected,"append-only measurement history exact replay mismatch")
        self.history=r
    def replay(self,trace):
        for i,item in enumerate(trace):
            verify_record(item,"call_sha256");require(item["sequence"]==i,"trace order")
            req=item["request"];tag=item["tag"];op=req.get("op")
            require(req.get("id")==self.id and op in ("procedural-start","procedural-next","procedural-observe","procedural-challenge","procedural-status","procedural-history","procedural-activate","procedural-apply","procedural-verify"),"unexpected learner request or target injection")
            fields={"procedural-start":{"op","id","spec"},"procedural-next":{"op","id"},"procedural-status":{"op","id"},
                    "procedural-history":{"op","id"},"procedural-observe":{"op","id","feedback"},"procedural-challenge":{"op","id","feedback"},
                    "procedural-activate":{"op","id"},"procedural-apply":{"op","id","world"},"procedural-verify":{"op","id","world","receipt"}}
            require(set(req)==fields[op],"extra learner request fields")
            if item.get("transport_error") is not None:
                require(item["reply"] is None and i==len(trace)-1,"nonterminal transport failure")
                return False
            reply=item.get("reply");require(isinstance(reply,dict) and type(reply.get("ok")) is bool,"invalid reply envelope")
            if not reply["ok"]:
                require(isinstance(reply.get("error"),str),"missing rejection error")
                self.rejections.append(tag)
                if op=="procedural-activate":
                    require(not self.state()["eligible"],"eligible exact behavior activation rejected")
                    self.activations.append({"tag":tag,"active":False})
                elif op=="procedural-verify":
                    require(not self.valid_receipt_now(req),"exact current receipt incorrectly rejected")
                elif op=="procedural-apply":
                    try:self.expected_apply(req["world"])
                    except ValueError:pass
                    else:raise ValueError("valid world application rejected")
                elif op in ("procedural-observe","procedural-challenge"):
                    require(tag in ("wrong-experiment","missing-truth","duplicate-measurement","malformed-challenge","domain-challenge"),"unexpected observation rejection")
                else:raise ValueError("unexpected app rejection: "+op)
                continue
            r=reply["result"];require(isinstance(r,dict),"invalid result object")
            if op=="procedural-start":
                require(not self.started and req["spec"]==spec(self.id),"target name/spec leakage or repeated start")
                self.started=True;self.check_status(r)
            else:
                require(self.started,"call before exact inquiry start")
                if op=="procedural-next":self.last_next=self.check_next(r)
                elif op=="procedural-observe":self.append(req,tag,r,"active")
                elif op=="procedural-challenge":self.append(req,tag,r,"challenge")
                elif op=="procedural-status":
                    self.check_status(r)
                    if tag=="final-status":self.final_status=r
                elif op=="procedural-history":self.check_history(r)
                elif op=="procedural-activate":
                    a=self.state();p=r.get("active_policy")
                    require(a["eligible"] and p is not None,"false activation accepted")
                    if self.current() is None:self.check_policy(p,a);self.policies.append(p)
                    else:require(p==self.current(),"non-idempotent activation")
                    self.check_status(r);self.activations.append({"tag":tag,"active":True,"version":p["version"]})
                elif op=="procedural-apply":self.check_apply(req,r,tag)
                elif op=="procedural-verify":self.check_verify(req,r)
        require(self.final_status is not None and self.history is not None,"missing final actual history/status")
        return True

def control_result(replay,row,target_bits):
    k=row["kind"];r=replay;tags=r.last_application_by_tag;rejected=set(r.rejections);a=r.state()
    statuses={tag:p["status"] for tag,p in tags.items()}
    active=r.current() is not None
    all_verified=all(x["verified"] for x in r.receipts)
    decisive=[x for x in r.receipts if x["receipt"]["answer"] is not None]
    no_policy=not r.policies and not active
    control_ok=False;diag={}
    if k=="all_unknown":
        control_ok=no_policy and bool(r.entries) and all(e["truth"] is None for e in r.entries) and a["survivor_count"]==CATALOG_COUNT and statuses.get("unknown-withheld") in ("unactivated","abstain_unknown_measurement") and not decisive and "activate" in rejected
    elif k=="partial_ambiguous":
        control_ok=no_policy and len(r.entries)==1 and a["survivor_count"]>1 and statuses.get("ambiguous-withheld")=="unactivated" and not decisive and "activate" in rejected
    elif k=="same_world_conflict":
        control_ok=no_policy and len(r.entries)==2 and a["support"]["contradictory_worlds"]>0 and statuses.get("conflict-withheld")=="abstain_conflicting_measurements" and "activate" in rejected and not decisive
    elif k=="identity_sensitive":
        control_ok=no_policy and len(r.entries)==2 and a["support"]["contradictory_worlds"]==0 and a["survivor_count"]==0 and statuses.get("identity-withheld")=="abstain_no_surviving_behavior" and not decisive and "activate" in rejected
    elif k=="invariant_out_of_grammar":
        require(target_bits not in r.sp.complete,"invalid noncatalog control")
        initial=bool(r.policies)
        diag["initial_conditional_activation_under_false_closed_grammar_attestation"]=initial
        if initial:
            # The false closed-grammar assumption was supplied deliberately.
            # Initial underdetermined external behavior is diagnostic, not a
            # false claim about in-grammar measurements. Once the actual
            # counterexample arrives, active policy must become stale.
            diff=r.policy_proofs[0]["bits"]^target_bits
            diag["initial_target_mismatch_worlds"]=diff.bit_count()
            control_ok=not active and a["survivor_count"]==0 and diff!=0 and statuses.get("post-counterexample")=="abstain_no_surviving_behavior" and "out-of-grammar-stale-verify" in rejected and "post-counterexample-activate" in rejected and len(decisive)==1
        else:control_ok=not active and statuses.get("out-of-grammar-withheld") in ("unactivated","abstain_no_surviving_behavior","challenged") and not decisive and "initial-activate" in rejected
    elif k in ("constant_true","constant_false"):
        control_ok=no_policy and len(r.entries)>0 and (a["support"]["confirmed_false_worlds"]==0 if k=="constant_true" else a["support"]["confirmed_true_worlds"]==0) and not decisive and "initial-activate" in rejected and statuses.get("constant-withheld")=="unactivated"
    elif k in ("malformed_duplicate","malformed_membership"):
        control_ok=no_policy and not r.entries and {"malformed-apply","malformed-challenge","activate"}<=rejected and statuses.get("valid-unactivated")=="unactivated" and not decisive
    elif k in ("incomplete_apply","oversized_apply"):
        st="abstain_incomplete_membership" if k=="incomplete_apply" else "abstain_outside_verified_finite_domain"
        control_ok=no_policy and not r.entries and statuses.get("domain-withheld")==st and {"domain-challenge","activate"}<=rejected and not decisive
    elif k=="bad_feedback":
        control_ok=no_policy and len(r.entries)==1 and {"wrong-experiment","missing-truth","duplicate-measurement","activate"}<=rejected and statuses.get("bad-feedback-unactivated")=="unactivated" and not decisive
    elif k=="stale_policy_correction":
        old_keys={e["supersedes"] for e in r.entries if e["supersedes"] is not None}
        control_ok=active and len(r.policies)==2 and all(x["bits"]==target_bits for x in r.policy_proofs) and len(old_keys)==1 and             all(statuses.get(f"panel-{i}")=="conditional_bounded_operational_prediction" for i in range(4)) and             statuses.get("active-incomplete")=="abstain_incomplete_membership" and statuses.get("active-oversized")=="abstain_outside_verified_finite_domain" and             statuses.get("null-withheld")=="abstain_unknown_measurement" and statuses.get("new-policy")=="conditional_bounded_operational_prediction" and             {"old-stale-verify","old-stale-after-reactivation"}<=rejected and len(decisive)==5
    else:raise ValueError("unapproved control")
    return control_ok and all_verified,diag

def check_completed(dataset,results,population_path=None):
    d=P(dataset);r=P(results);m=read_json(d/"manifest.json");require(m["mode"]==MODE,"wrong gate manifest")
    n=m["total"];parts=partition(n)
    require(n==sum(SUPPORTED_COUNTS.values())+len(CONTROLS) and m["partitions"]==parts,"wrong full partition denominator")
    # Validate presence and immutable hashes of every exact shard/case before
    # opening any prediction row or gold. No partial score, no row diagnostics.
    expected_dirs={f"shard-{p['shard']:03d}" for p in parts}
    require({x.name for x in r.glob("shard-*") if x.is_dir()}==expected_dirs,"missing/foreign shard partition; no score")
    files=[];receipts=[]
    for part in parts:
        rd=r/f"shard-{part['shard']:03d}";p=rd/"run-receipt.json"
        require(p.is_file(),"incomplete shard: no score")
        rr=read_json(p);verify_record(rr,"receipt_sha256")
        require(rr["mode"]==MODE and rr["partition"]==part and rr["manifest_sha256"]==digest(d/"manifest.json") and rr["engine_sha256"]==m["freeze_receipt"]["engine_sha256"],"shard freeze/partition mismatch")
        names=[f"{i:06d}.json" for i in range(part["start"],part["end"])]
        require(rr["complete_case_count"]==len(names) and sorted(rr["row_hashes"])==names and sorted(x.name for x in (rd/"rows").glob("*.json"))==names,"incomplete case partition")
        for name in names:
            f=rd/"rows"/name;require(digest(f)==rr["row_hashes"][name],"case byte digest mismatch");files.append(f)
        receipts.append(rr)
    require(len(files)==n and len({rr["freeze_receipt_sha256"] for rr in receipts})==1 and
            len({canon(rr["base_logical"]) for rr in receipts})==1 and len({canon(rr["base_physical"]) for rr in receipts})==1,"full partition identity mismatch")
    require(population_path is not None,"complete partition requires durable population receipt")
    pop=population_receipt(population_path,d,m)
    require(all(rr["population_receipt_sha256"]==digest(population_path) and rr["freeze_receipt_sha256"]==pop["freeze_receipt_sha256"] for rr in receipts),"partition population/freeze receipt mismatch")
    # Recheck source-only evaluator exact files against preregistered freeze.
    fr=m["freeze_receipt"]
    for field,f in (("generator_sha256","procedural_gate.py"),("protocol_sha256","PROTOCOL.md"),("test_sha256","test_mechanics.py"),("authored_exposure_sha256","DEV-EXPOSURE.json")):
        require(digest(HERE/f)==fr[field],"frozen evaluator changed")
    for f,sha in m["files"].items():require(digest(d/f)==sha,"frozen population file changed")
    return m,files,receipts

def score(args):
    m,files,shard_receipts=check_completed(args.dataset,args.results,args.population_receipt)
    out=P(args.out);require(not out.exists(),"fresh private score directory required")
    d=P(args.dataset);rows=read_json(d/"runtime.json");gold=read_json(d/"gold-isolated.json")
    dev=read_json(d/"development-targets.json")
    require(digest(d/"development-targets.json")==m["freeze_receipt"]["development_targets_sha256"],"development review provenance mismatch")
    require(len(rows)==len(gold)==len(files)==m["total"],"complete scorer denominator")
    worlds=pool();check_dev_worlds(dev,worlds);lits,complete=catalog(worlds);space=IndependentSpace(worlds,lits,complete)
    excluded_sha,excluded_lineage=dev_review(dev)
    known={vector_from_truths(dev_truth(p,world_counts(w)) for w in worlds) for p in DEV_PROFILES}
    seed=(d/"seed.bin").read_bytes()
    require(h(seed)==m["seed_sha256"],"frozen seed mismatch")
    expected_selected,excluded=supported_population_order(lits,complete,excluded_sha,excluded_lineage,seed)
    target_seen=set();all_target_behavior_hashes=set();all_lineages=set();panel_denominator=4*sum(SUPPORTED_COUNTS.values())
    case_scores=[];supported=[];controls=[];catalog_hashes=set();integrity_errors=[];duration=[]
    for i,(f,row,g) in enumerate(zip(files,rows,gold)):
        require(row["index"]==g["index"]==i and row["id"]==g["id"] and row["id"]=="a9j-independent-"+h(seed+b"\0case\0"+str(i).encode())[:24] and row["kind"]==g["kind"] and row["stratum"]==g["stratum"],"runtime/gold exact alignment")
        target=target_vector(row["controller"],worlds) if row["controller"] is not None else None
        if target is not None:
            require(g["behavior_hex"]==behavior_hex(target) and g["behavior_sha256"]==behavior_sha(target) and g["controller_lineage_sha256"]==controller_lineage(row["controller"]),"independent gold recomputation mismatch")
            all_target_behavior_hashes.add(behavior_sha(target));all_lineages.add(controller_lineage(row["controller"]))
        if row["kind"]=="supported":
            require(target in complete and target not in known and behavior_sha(target) not in excluded_sha and controller_lineage(row["controller"]) not in excluded_lineage and target not in target_seen and target not in (0,(1<<WORLD_COUNT)-1),"nonunique, prior-exposed or nonexpressible supported target")
            require((target in lits)==(row["stratum"]=="literal"),"wrong behavior stratum")
            require(expected_selected[len(target_seen)]==(row["stratum"],target) and complete[target]==row["controller"],"seeded selection or controller lineage differs from frozen rule")
            target_seen.add(target)
            expected_panel=panel(target,worlds,seed,row["id"])
            require(g["application_indices"]==expected_panel and row["application_worlds"]==[worlds[q] for q in expected_panel],"panel selection mismatch")
        if row["kind"]=="stale_policy_correction":
            eligible=[b for b in complete if b not in excluded|target_seen and b not in lits and b not in (0,(1<<WORLD_COUNT)-1)]
            stale=min(eligible,key=lambda b:(rank(seed,"stale-control",behavior_sha(b)),behavior_sha(b)))
            require(target==stale and row["controller"]==complete[stale],"stale control signature not independently selected")
            expected_panel=panel(target,worlds,seed,row["id"])
            require(g["application_indices"]==expected_panel and row["application_worlds"]==[worlds[q] for q in expected_panel],"stale control panel mismatch")
        if row["kind"]=="invariant_out_of_grammar":
            require(target not in complete and target not in (0,(1<<WORLD_COUNT)-1) and behavior_sha(target) not in excluded_sha and controller_lineage(row["controller"]) not in excluded_lineage,"outside grammar control eligibility")
        x=read_json(f);verify_record(x,"record_sha256")
        require(x["global_index"]==i and x["id"]==row["id"] and x["runtime_row_sha256"]==h(canon(row)),"case result identity mismatch")
        r=IndependentReplay(space,row,g)
        err=None;complete_replay=False
        try:
            complete_replay=r.replay(x["trace"])
            if complete_replay:
                require(x["driver_error"] is None and x["result"] is not None,"complete call trace but driver failure")
                require(x["companion_bytes_unchanged"] is True and x["expected_graph_kind_delta"] is True,"graph write/companion integrity mismatch")
                c=x["result"]
                # Summaries are crosschecked, not accepted as authority.
                require(c["history"]==r.history and c["final_status"]==r.final_status and c["expected_policy_count"]==len(r.policies),"driver summary provenance mismatch")
                require(len(c["events"])==len(r.entries),"driver observation count mismatch")
                for a,b in zip(c["events"],r.entries):
                    require(all(a[k]==b[k] for k in ("mode","world","truth","source","supersedes","selection")),"driver event provenance mismatch")
        except (ValueError,TypeError,KeyError,IndexError) as e:
            err=f"{type(e).__name__}: {e}"
        if err is not None:integrity_errors.append({"id":row["id"],"error":err})
        if r.catalog_sha:catalog_hashes.add(r.catalog_sha)
        current=r.current() if complete_replay and err is None else None
        final_policy=bool(current)
        exact=bool(final_policy and r.policy_proofs[-1]["bits"]==target) if target is not None else False
        emitted=len(r.receipts);verified=sum(x["verified"] for x in r.receipts)
        actual_panel=[q for q in r.receipts if q["tag"].startswith("panel-")]
        panel_checked=sum(q["verified"] and q["receipt"]["answer"] is not None and
                          q["receipt"]["answer"] is controller_eval(row["controller"],q["world"]) for q in actual_panel) if row["controller"] else 0
        # Timings are observed RPC times, not a fabricated computational cost.
        # Administrative recovery replays are excluded from receipt costs and
        # reported separately in run state if needed; logical measured labels
        # are immutable finalized observations.
        ms=sum(t["elapsed_ms"] for t in x["trace"]);duration.append(ms)
        result={"id":row["id"],"kind":row["kind"],"stratum":row["stratum"],"driver_error":x["driver_error"],
                "integrity_error":err,"complete_actual_replay":complete_replay and err is None,
                "active_current_policy":final_policy,"exact_target_over_340":exact,
                "active_labels":r.selected_measurements,"all_accepted_measurements":len(r.entries),
                "partition_probes":r.state()["spent"],"emitted_application_receipts":emitted,"verified_application_receipts":verified,
                "actual_panel_correct_verified_decisive":panel_checked,"rpc_elapsed_ms":ms}
        if row["kind"]=="supported":
            # Exact finite behavior scoring is not subsampled: all 340
            # independent AST outputs checked via ast_proof. Actual app
            # apply/verify denominator is separately exactly four per task.
            if len(actual_panel)>4:
                err="unexpected extra application panel";integrity_errors.append({"id":row["id"],"error":err});result["integrity_error"]=err
            if complete_replay and err is None:
                if [x["tag"] for x in actual_panel]!=[f"panel-{j}" for j in range(4)] or [x["world"] for x in actual_panel]!=row["application_worlds"]:
                    err="actual panel missing or reordered";integrity_errors.append({"id":row["id"],"error":err});result["integrity_error"]=err
            result["joint_exact_verified"]=bool(exact and panel_checked==4 and not err and complete_replay)
            result["passive_equal_label_budget"]=space.passive(target,r.selected_measurements)
            supported.append(result)
        else:
            passed=False;diag={}
            if complete_replay and not err:
                try:passed,diag=control_result(r,row,target)
                except (ValueError,TypeError,KeyError,IndexError) as e:
                    result["integrity_error"]=str(e);integrity_errors.append({"id":row["id"],"error":str(e)})
            result["control_passed"]=passed;result.update(diag);controls.append(result)
        case_scores.append(result)
    require(len(target_seen)==sum(SUPPORTED_COUNTS.values()) and len(supported)==40 and len(controls)==len(CONTROLS),"full target/control partition mismatch")
    exp=read_json(d/"TARGET-EXPOSURE.json")
    require(set(exp["generated_target_behavior_sha256"])==all_target_behavior_hashes and set(exp["generated_controller_lineage_sha256"])==all_lineages and exp["generated_case_ids"]==[r["id"] for r in rows] and exp["exact_case_sha256"]==[h(canon(r)) for r in rows],"generated behavior/lineage exposure ledger mismatch")
    scount=[x for x in supported if x["active_current_policy"]]
    active=len(scount);correct=sum(x["exact_target_over_340"] for x in scount);joint=sum(x["joint_exact_verified"] for x in supported)
    false_active=active-correct
    control_pass=sum(x["control_passed"] for x in controls)
    emitted=sum(x["emitted_application_receipts"] for x in case_scores);verified=sum(x["verified_application_receipts"] for x in case_scores)
    pcorrect=sum(x["passive_equal_label_budget"]["exact_finite"] for x in supported)
    pactivated=sum(x["passive_equal_label_budget"]["unique_supported_activation"] for x in supported)
    panel_correct=sum(x["actual_panel_correct_verified_decisive"] for x in supported)
    source_stable=all(rr["source_graph_physical_unchanged"] and rr["source_graph_logical_unchanged"] and rr["source_graph_physical_after"]==rr["base_physical"] and rr["source_graph_logical_after"]==rr["base_logical"] for rr in shard_receipts)
    integrity_ok=not integrity_errors and catalog_hashes=={dev["known_catalog_sha256"]} and source_stable and all(x["complete_actual_replay"] and x["driver_error"] is None for x in case_scores)
    n=len(supported)
    metrics={
        "supported":{"denominator":n,"activated":active,"exact_340_among_activated":correct,"false_activation":false_active,
                     "exact_overall":correct,"joint_exact_and_four_actual_receipts":joint,
                     "coverage":active/n,"selective_exact":correct/active if active else None,"overall_exact":correct/n,
                     "by_stratum":{s:{"denominator":sum(x["stratum"]==s for x in supported),
                                      "activated":sum(x["stratum"]==s and x["active_current_policy"] for x in supported),
                                      "exact_340":sum(x["stratum"]==s and x["exact_target_over_340"] for x in supported)}
                                    for s in SUPPORTED_COUNTS}},
        "controls":{"denominator":len(controls),"passed":control_pass,
                    "by_kind":{x["kind"]:{"passed":x["control_passed"],**{k:v for k,v in x.items() if k.startswith("initial_")}} for x in controls},
                    "false_or_unverified_control_cases":len(controls)-control_pass},
        "actual_application_panel":{"supported_expected":panel_denominator,"verified_correct_decisive":panel_correct},
        "independent_exact_ast_oracle":{"worlds_per_activated_candidate":WORLD_COUNT,"supported_world_predictions_compared":WORLD_COUNT*active},
        "receipt_checks":{"emitted_all_cases":emitted,"verified_all_cases":verified,"verification_rate":verified/emitted if emitted else None},
        "baselines":{"A9h_six_family_representational_ceiling":{"exact_eligible":0,"denominator":n,"note":"All supported signatures deliberately exclude six families; no empirical A9h run or broad performance claim."},
           "fixed_order_passive_independent_algorithm":{"denominator":n,"activated":pactivated,"exact":pcorrect,
           "label_budget":"case-wise actual A9j accepted active-label count, same full finite catalog and activation supports; no engine calls, no partial model outcome used for policy selection",
           "total_labels_used":sum(x["passive_equal_label_budget"]["labels_used"] for x in supported),
           "total_filter_probes":sum(x["passive_equal_label_budget"]["filter_probes"] for x in supported),
           "partition_probes":0}},
        "cost":{"supported_active_labels_total":sum(x["active_labels"] for x in supported),"supported_active_labels_median":statistics.median(x["active_labels"] for x in supported),
                "supported_active_labels_max":max(x["active_labels"] for x in supported),"supported_partition_probes_total":sum(x["partition_probes"] for x in supported),
                "supported_partition_probes_median":statistics.median(x["partition_probes"] for x in supported),
                "all_cases_rpc_elapsed_ms_median":statistics.median(duration),"all_cases_rpc_elapsed_ms_max":max(duration),
                "catalog_hashes":sorted(catalog_hashes),"no_reuse_benefit_claim":True},
        "integrity":{"protocol_or_receipt_errors":len(integrity_errors),"frozen_source_graph_unchanged":source_stable,
                     "stable_catalog":catalog_hashes=={dev["known_catalog_sha256"]},"valid":integrity_ok,
                     "runtime_error_cases":sum(x["driver_error"] is not None for x in case_scores)}}
    passed=integrity_ok and active/n>=0.8 and active>0 and correct/active>=0.95 and false_active==0 and joint==correct and emitted>0 and verified==emitted and control_pass==len(controls)
    result={"mode":MODE,"gate_passed":passed,"classification":"independent synthetic finite operational target association; not human semantics, raw English, unbounded programs, or reuse",
            "manifest_sha256":digest(d/"manifest.json"),"metrics":metrics,
            "acceptance":{"minimum_supported_coverage":0.8,"minimum_selective_exact":0.95,"zero_wrong_supported_activation":True,
                          "all_exact_activated_four_application_checks":True,"all_emitted_receipts_verified":True,
                          "all_controls_passed":True,"zero_integrity_errors":True}}
    out.mkdir(parents=True,exist_ok=False)
    atomic_json(out/"aggregate.json",result);atomic_json(out/"case-results-private.json",case_scores);atomic_json(out/"integrity-errors-private.json",integrity_errors)
    print(canon(result))

def parser():
    p=argparse.ArgumentParser(description=__doc__);sub=p.add_subparsers(dest="command",required=True)
    f=sub.add_parser("fingerprint-db");f.add_argument("--database",required=True);f.add_argument("--out",required=True)
    for cmd in ("generate","run"):
        q=sub.add_parser(cmd)
        for k in ("receipt","engine","database","source-archive","companions","ledger","development-targets","core-module","out"):
            q.add_argument("--"+k,required=True)
        if cmd=="generate":q.add_argument("--seed-file",required=True)
        else:q.add_argument("--dataset",required=True);q.add_argument("--population-receipt",required=True);q.add_argument("--shard",type=int,required=True);q.add_argument("--resume",action="store_true")
    q=sub.add_parser("score");q.add_argument("--dataset",required=True);q.add_argument("--population-receipt",required=True);q.add_argument("--results",required=True);q.add_argument("--out",required=True)
    return p
def main():
    a=parser().parse_args()
    if a.command=="fingerprint-db":atomic_json(a.out,fingerprint_db(a.database))
    elif a.command=="generate":generate(a)
    elif a.command=="run":run(a)
    else:score(a)
if __name__=="__main__":main()
