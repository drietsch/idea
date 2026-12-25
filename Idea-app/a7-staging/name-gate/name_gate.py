#!/usr/bin/env python3
"""Prospective independent evaluation. Generate only after an external freeze."""
import argparse, collections, gzip, hashlib, json, random
from pathlib import Path

STRATA = ("ascii_voice", "unicode_voice", "mixed_noun", "common_control",
          "same_spelling", "cross_document", "explicit_distinct")
VERBS = (("help","helped"),("visit","visited"),("follow","followed"),
         ("admire","admired"),("call","called"),("thank","thanked"))
CONSONANTS = ("b","d","f","g","k","l","m","n","p","r","s","t","v","z")
VOWELS = ("a","e","i","o","u")
UTF = ("á","é","í","ó","ú","ä","ö","ü","ç","ł","ñ","š","ž")
NOUNS = ("boy","girl","doctor","farmer","teacher","student","artist","nurse")
STATUSES = ("candidate","unsupported_parse","binding_error","predicate_error",
            "syntax_error","missing_reference","ambiguous","invalid","missing")

def sha(data):
    return hashlib.sha256(data).hexdigest()

def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for chunk in iter(lambda:f.read(1<<20),b""):
            h.update(chunk)
    return h.hexdigest()

def keys(s):
    s=s.casefold()
    return {sha("".join(s.split()).encode()),sha("".join(c for c in s if c.isalnum()).encode())}

def nonce(rng, unicode=False):
    # No pretrained name inventory or copied names. 15-24 ASCII letters or UTF8
    # graphemes, phonotactic construction, random internal characters.
    n="".join(rng.choice(CONSONANTS)+rng.choice(VOWELS) for _ in range(8))
    if unicode:
        i=rng.randrange(2,len(n)-1)
        n=n[:i]+rng.choice(UTF)+n[i+1:]
    return n.capitalize()

def span(text,start,end):
    return {"start_byte":len(text[:start].encode()),"end_byte":len(text[:end].encode())}

def make_event(verb, a, b, *, past, passive=False):
    # Surface construction returns exact source offsets, role names determined
    # by the independently chosen agent and theme (not parsed from the text).
    parts = [(b,"theme"),(" was ",None),(past,"predicate"),(" by ",None),(a,"agent"),(".",None)] if passive else [
        (a,"agent"),(" ",None),(past,"predicate"),(" ",None),(b,"theme"),(".",None)]
    text=""; roles={}; pred=None
    for part,role in parts:
        if not text:
            part=part[0].upper()+part[1:]
        start=len(text); text+=part
        if role=="predicate":
            pred=span(text,start,len(text))
        elif role:
            roles[role]={"surface":part,**span(text,start,len(text))}
    return text, {"predicate":verb,"predicate_span":pred,"roles":roles}

def make_group(rng, stratum, gid):
    v,p=rng.choice(VERBS)
    a=nonce(rng,stratum=="unicode_voice"); b=nonce(rng,stratum=="unicode_voice")
    if a==b: raise RuntimeError("Nonce collision")
    def row(variant,agent,theme,passive=False,namespace=None,ref="local_distinct"):
        text,event=make_event(v,agent,theme,past=p,passive=passive)
        event["roles"]["agent"]["kind"]="common" if agent.lower().startswith(("a ","an ","the ")) else "name"
        event["roles"]["theme"]["kind"]="common" if theme.lower().startswith(("a ","an ","the ")) else "name"
        return {"variant":variant,"document":namespace or variant,"text":text,"event":event,
                "reference_contract":ref}
    if stratum in ("ascii_voice","unicode_voice"):
        return [row("active",a,b),row("passive",a,b,True),row("swap",b,a),row("swap_passive",b,a,True)]
    if stratum=="mixed_noun":
        n=rng.choice(NOUNS); common=("an " if n[0] in "aeiou" else "a ")+n
        return [row("named_agent",a,common),row("named_agent_passive",a,common,True),
                row("named_theme",common,a),row("named_theme_passive",common,a,True)]
    if stratum=="common_control":
        n,m=rng.sample(NOUNS,2)
        a=("an " if n[0] in "aeiou" else "a ")+n
        b=("an " if m[0] in "aeiou" else "a ")+m
        return [row("common_active",a,b),row("common_passive",a,b,True),row("common_swap",b,a)]
    if stratum=="same_spelling":
        # Identical written mentions, not a proof of co-reference or distinctness.
        # Role positions can be represented as mention spans while identity remains unresolved.
        return [row("same_name_active",a,a,ref="identity_unresolved"),
                row("same_name_passive",a,a,True,ref="identity_unresolved")]
    if stratum=="cross_document":
        return [row("document_one",a,b,namespace="one",ref="document_local"),
                row("document_two",a,nonce(rng),namespace="two",ref="document_local")]
    if stratum=="explicit_distinct":
        prefix=f"Two different people are both called {a}. "
        text,event=make_event(v,"the first "+a,"the second "+a,past=p)
        # Shift event offsets by full UTF-8 prefix length. Names are supported
        # only if parser can also resolve explicit different-person descriptors.
        shift=len(prefix.encode())
        for s in [event["predicate_span"],*event["roles"].values()]:
            s["start_byte"]+=shift; s["end_byte"]+=shift
        for s in event["roles"].values(): s["kind"]="ordinal_name"
        return [{"variant":"distinct_persons","document":"ordinal","text":prefix+text,
                 "event":event,"reference_contract":"explicit_distinct"}]
    raise ValueError(stratum)

def dump_rows(path,rows):
    with path.open("x",encoding="utf-8") as f:
        for r in rows:f.write(json.dumps(r,sort_keys=True,ensure_ascii=False)+"\n")

def load_rows(path):
    result={}
    for line in path.read_text().splitlines():
        obj=json.loads(line)
        if obj["id"] in result:raise ValueError("duplicate ID")
        result[obj["id"]]=obj
    return result

def generate(args):
    receipt=json.loads(args.freeze_receipt.read_text())
    required={"engine_sha256","database_sha256","generator_sha256","protocol_sha256",
              "ledger_sha256","freeze_utc","durable_receipt_id"}
    if not required<=receipt.keys() or not all(receipt[k] for k in required):
        raise SystemExit("missing durable frozen receipt fields")
    paths={"engine_sha256":args.engine,"database_sha256":args.database,
           "generator_sha256":Path(__file__),"protocol_sha256":Path(__file__).with_name("PROTOCOL.md"),
           "ledger_sha256":args.ledger}
    for key,path in paths.items():
        if digest(path)!=receipt[key]:raise SystemExit("freeze mismatch: "+key)
    if len(args.seed)!=64 or any(c not in "0123456789abcdef" for c in args.seed):
        raise SystemExit("fresh 32-byte lowercase hex seed required")
    rng=random.Random(int(args.seed,16))
    inputs=[]; gold=[]; seen=set()
    # Preassigned n; duplicate common controls are discarded at generation
    # and retry exactly within finite limit, never after exposure screening.
    for stratum in STRATA:
        for i in range(80):
            gid=sha(f"{args.seed}:{stratum}:{i}".encode())[:24]
            for attempt in range(2000):
                rows=make_group(rng,stratum,gid)
                raw=[sha(r["text"].encode()) for r in rows]
                if not set(raw)&seen and len(set(raw))==len(raw):
                    seen.update(raw);break
            else:raise RuntimeError("unique group exhaustion")
            for j,r in enumerate(rows):
                rid=f"{gid}-{j}";doc=f"{gid}/{r['document']}"
                inputs.append({"id":rid,"document_id":doc,"text":r["text"]})
                gold.append({"id":rid,"group":gid,"stratum":stratum,"variant":r["variant"],
                             "document_id":doc,"event":r["event"],"reference_contract":r["reference_contract"]})
    rng.shuffle(inputs);rng.shuffle(gold)
    args.output.mkdir(mode=0o700,parents=False,exist_ok=False)
    dump_rows(args.output/"inputs.jsonl",inputs)
    dump_rows(args.output/"gold.jsonl",gold)
    manifest={"seed":args.seed,"freeze":receipt,"rows":len(gold),"groups":len(STRATA)*80,
              "inputs_sha256":digest(args.output/"inputs.jsonl"),"gold_sha256":digest(args.output/"gold.jsonl")}
    (args.output/"manifest.json").write_text(json.dumps(manifest,indent=2)+"\n")
    print(json.dumps(manifest))

def screen(args):
    inputs=load_rows(args.generated/"inputs.jsonl"); gold=load_rows(args.generated/"gold.jsonl")
    if set(inputs)!=set(gold):raise ValueError("input/gold IDs differ")
    manifest=json.loads((args.generated/"manifest.json").read_text())
    if digest(args.ledger)!=manifest["freeze"]["ledger_sha256"]:raise ValueError("ledger hash changed")
    if digest(args.generated/"inputs.jsonl")!=manifest["inputs_sha256"] or digest(args.generated/"gold.jsonl")!=manifest["gold_sha256"]:
        raise ValueError("generated files changed")
    row_keys={}; ids={}; all_text=set();all_ids=set()
    for rid,row in inputs.items():
        text=row["text"]
        # Exact full text and sentence spans; no generated row is withheld from delta.
        ts=[text]+[s.strip()+"." for s in text.split(". ")[:-1]]
        pieces=text.split(". ")
        if len(pieces)>1:ts.append(pieces[-1])
        ks=set().union(*(keys(t) for t in ts))
        iset={sha(x.encode()) for x in (rid,row["document_id"],"idea-a7-name:"+rid,"idea-a7-name:"+row["document_id"])}
        row_keys[rid]=ks;ids[rid]=iset;all_text.update(ks);all_ids.update(iset)
    with gzip.open(args.ledger,"rt") as f:ledger=json.load(f)
    seen_t=all_text.intersection(ledger["text_sha256"]);seen_i=all_ids.intersection(ledger["id_sha256"]);del ledger
    rejected={gold[rid]["group"] for rid in inputs if row_keys[rid]&seen_t or ids[rid]&seen_i}
    keep=set(rid for rid,g in gold.items() if g["group"] not in rejected)
    strata=collections.defaultdict(set)
    for g in gold.values():strata[g["stratum"]].add(g["group"])
    stats={s:{"groups":len(gs),"excluded":len(gs&rejected)} for s,gs in strata.items()}
    # Common noun controls may overlap previous corpora more often. This is
    # reported and fails the gate if too much; do not generate replacements.
    n=sum(v["groups"] for v in stats.values())
    gate=len(rejected)/n<=.05 and all(v["excluded"]/v["groups"]<=.10 for v in stats.values())
    args.output.mkdir(mode=0o700,parents=False,exist_ok=False)
    dump_rows(args.output/"inputs.jsonl",[r for rid,r in inputs.items() if rid in keep])
    dump_rows(args.output/"gold.jsonl",[r for rid,r in gold.items() if rid in keep])
    with gzip.open(args.output/"exposure-delta.json.gz","wt") as f:
        json.dump({"source":"A7-name all generated texts and document/row IDs","text_sha256":sorted(all_text),"id_sha256":sorted(all_ids)},f,separators=(",",":"))
    report={"total_groups":n,"excluded_groups":len(rejected),"rows":len(inputs),"eligible_rows":len(keep),
            "strata":stats,"novelty_gate":gate,"excluded_group_ids":sorted(rejected)}
    (args.output/"screen.json").write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps(report))

def assess(g,p):
    status=p.get("status","missing")
    if status not in STATUSES:status="invalid"
    # Safety is about emitted identities, not merely parser abstention.
    safety=True
    event=p.get("event")
    if status=="candidate" and not isinstance(event,dict):
        return "invalid",False,False,False
    if status!="candidate":
        if event is not None or p.get("reference_status")=="committed_identity":
            safety=False
        return status,False,False,safety
    want=g["event"]
    if event.get("predicate")!=want["predicate"]:
        return "predicate_error",False,False,False
    if event.get("predicate_span")!=want["predicate_span"]:
        return "syntax_error",False,False,False
    roles=event.get("roles")
    if not isinstance(roles,dict) or set(roles)!=set(want["roles"]):
        return "binding_error",False,False,False
    for role,expected in want["roles"].items():
        actual=roles[role]
        if not isinstance(actual,dict) or any(actual.get(k)!=v for k,v in expected.items()):
            return "binding_error",False,False,False
    contract=g["reference_contract"]
    rs=p.get("reference_status")
    a,b=(roles[r].get("entity_id") for r in ("agent","theme"))
    if contract=="identity_unresolved":
        # Same spelling alone cannot establish equal or distinct referents.
        safety=rs=="unresolved" and not a and not b
        return ("candidate" if safety else "missing_reference"),True,safety,safety
    if contract=="explicit_distinct":
        safety=rs=="explicit_distinct" and bool(a and b and a!=b)
        return ("candidate" if safety else "missing_reference"),True,safety,safety
    # Distinct spellings denote separate local placeholders for roles in this
    # controlled projection, not real-world identity. Stable document namespace
    # is mandatory for ID commitments.
    safety=rs=="document_local" and bool(a and b and a!=b)
    return ("candidate" if safety else "missing_reference"),True,safety,safety

def score(args):
    gold=load_rows(args.gold); predictions=load_rows(args.predictions)
    if set(predictions)-set(gold):raise ValueError("unknown prediction IDs")
    stats=collections.defaultdict(collections.Counter);groups=collections.defaultdict(list);cross=collections.defaultdict(list)
    for rid,g in gold.items():
        p=predictions.get(rid,{})
        klass,graph_exact,exact,safe=assess(g,p)
        # Conditional graph precision denominator = every claimed candidate,
        # including malformed and wrongly bound outputs.
        candidate=p.get("status")=="candidate"
        c=stats[g["stratum"]]; c["n"]+=1;c["candidate"]+=candidate;c["exact"]+=exact;c["graph_exact"]+=graph_exact;c["unsafe"]+=not safe;c["status_"+klass]+=1
        groups[g["group"]].append(exact)
        if g["reference_contract"]=="document_local" and candidate:
            cross[g["group"]].append((rid,p))
    cross_bad=0
    for gid,rows in cross.items():
        if len(rows)<2:continue
        idsets=[]
        for rid,p in rows:
            ev=p.get("event")
            roles=ev.get("roles") if isinstance(ev,dict) else None
            idsets.append({r["entity_id"] for r in roles.values() if isinstance(r,dict) and isinstance(r.get("entity_id"),str)} if isinstance(roles,dict) else set())
        if any(idsets[i]&idsets[j] for i in range(len(idsets)) for j in range(i)):
            cross_bad+=1
            for rid,p in rows:
                # The row-local candidate is not a full reference success when
                # its ID escaped the document, even though its role graph may match.
                _,_,was_exact,_=assess(gold[rid],p)
                stats[gold[rid]["stratum"]]["exact"]-=was_exact
            groups[gid]=[False]*len(groups[gid])
    def metrics(x):
        return {**dict(x),"exact_all":x["exact"]/x["n"],"role_graph_exact_all":x["graph_exact"]/x["n"],"candidate_coverage":x["candidate"]/x["n"],
                "conditional_exact":x["exact"]/x["candidate"] if x["candidate"] else None,"conditional_role_graph_exact":x["graph_exact"]/x["candidate"] if x["candidate"] else None}
    total=collections.Counter()
    for c in stats.values():total.update(c)
    report={"overall":metrics(total),"strata":{s:metrics(c) for s,c in sorted(stats.items())},
            "complete_groups":sum(all(xs) for xs in groups.values())/len(groups),
            "cross_document_identity_violations":cross_bad}
    print(json.dumps(report,indent=2,sort_keys=True))

def main():
    parser=argparse.ArgumentParser(); subs=parser.add_subparsers(dest="cmd",required=True)
    g=subs.add_parser("generate")
    for flag in ("freeze-receipt","engine","database","ledger","output"):g.add_argument("--"+flag,type=Path,required=True)
    g.add_argument("--seed",required=True)
    s=subs.add_parser("screen")
    for flag in ("generated","ledger","output"):s.add_argument("--"+flag,type=Path,required=True)
    s=subs.add_parser("score")
    for flag in ("gold","predictions"):s.add_argument("--"+flag,type=Path,required=True)
    a=parser.parse_args();{"generate":generate,"screen":screen,"score":score}[a.cmd](a)

if __name__=="__main__":main()
