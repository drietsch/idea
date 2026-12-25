#!/usr/bin/env python3
"""Independent controlled-language evaluator; no IDEA imports or model calls.

Generate only AFTER an externally saved candidate freeze. No data until main().
Private gold is separate from application inputs. See A6-EVALUATION.md.
"""
import argparse
import collections
import hashlib
import gzip
import json
import random
import re
from pathlib import Path

VERBS = [
    ("help", "helped"), ("visit", "visited"), ("follow", "followed"),
    ("admire", "admired"), ("observe", "observed"), ("call", "called"),
    ("avoid", "avoided"), ("thank", "thanked"),
]
# Recombination within a finite English lexicon, not a measure of unrestricted English.
PEOPLE = ["boy", "girl", "teacher", "doctor", "farmer", "student", "artist", "baker",
          "lawyer", "singer", "pilot", "manager", "driver", "nurse", "cook", "guard"]
NAMES = ["Aren", "Belen", "Ciren", "Damar", "Evin", "Faren", "Geran", "Halen",
         "Iven", "Jalen", "Kiren", "Loran", "Maren", "Neran", "Oren", "Pavel",
         "Ralen", "Saren", "Tarin", "Varen", "Waren", "Zalen"]
CATEGORIES = ("voice", "role_swap", "relative_subject", "relative_object", "complement",
              "negation", "ambiguity", "ditransitive")
LABELS = ("entails", "contradicts", "unknown", "ambiguous")

def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for buf in iter(lambda: f.read(1 << 20), b""):
            h.update(buf)
    return h.hexdigest()

def atom(verb, agent, patient, *, scope=(), recipient=None):
    """Unordered-event existential atom; lexical arguments remain ordered by role."""
    return (tuple(scope), verb, agent, patient, recipient)

def polar(world, probe):
    # Explicit negation only, NOT closed-world negation. Contradictory input is unsafe.
    pos, neg = world
    if probe in pos and probe in neg:
        return "ambiguous"
    if probe in pos:
        return "entails"
    if probe in neg:
        return "contradicts"
    return "unknown"

def expected(worlds, probe):
    alternatives = {polar(w, probe) for w in worlds}
    return alternatives.pop() if len(alternatives) == 1 else "ambiguous"

def active(a, past, b):
    return f"{a} {past} {b}."

def passive(a, past, b):
    return f"{b} was {past} by {a}."

def build_group(rng, category, i):
    # Select semantic participants first. Use names and descriptive noun phrases
    # in separate strata: the latter avoid conflating proper-name OOV with syntax.
    lexical = ("common_indefinite", "common_definite", "name")[i % 3]
    a, b, c, d = rng.sample(NAMES if lexical == "name" else PEOPLE, 4)
    if lexical == "common_definite":
        a, b, c, d = ["the " + n for n in (a, b, c, d)]
    elif lexical == "common_indefinite":
        a,b,c,d = [("an " if n[0] in "aeiou" else "a ") + n for n in (a,b,c,d)]
        # Existential class descriptors, not named individual identity.
    (v, p), (w, q) = rng.sample(VERBS, 2)
    x, y = atom(v, a, b), atom(v, b, a)
    z = atom(w, c, d)
    def denial(agent, verb, past, patient):
        if lexical == "common_indefinite":
            # "No N V-ed a M" denies the existence of an N-to-M event.
            # "A N did not V an M" merely asserts existence of a nonparticipant.
            return f"No {agent.split(' ',1)[1]} {past} {patient}."
        return f"{agent} did not {verb} {patient}."
    def world(pos=(), neg=()):
        return (set(pos), set(neg))
    def row(premise, worlds, probe, hypothesis, variant):
        return {"premise": [s[0].upper() + s[1:] for s in premise],
                "hypothesis": hypothesis[0].upper() + hypothesis[1:],
                "worlds": worlds, "query": probe, "variant": variant,
                "lexical_stratum": lexical}
    # Every block tests multiple semantic demands on common lexical material;
    # all members stay together when calculating exact counterexample group score.
    if category == "voice":
        return [row([active(a,p,b)], [world([x])], x, passive(a,p,b), "active_to_passive"),
                row([passive(a,p,b)], [world([x])], x, active(a,p,b), "passive_to_active"),
                row([passive(b,p,a)], [world([y])], x, active(a,p,b), "same_words_wrong_roles")]
    if category == "role_swap":
        return [row([active(a,p,b)], [world([x])], x, active(a,p,b), "copy"),
                row([active(b,p,a)], [world([y])], x, active(a,p,b), "reversed"),
                row([active(b,p,a), denial(a,v,p,b)], [world([y],[x])], x, active(a,p,b), "negated_reversed")]
    if category == "relative_subject":
        # A who V B W C: relative agent is A; matrix agent A. Names use
        # nonrestrictive commas because a proper name already identifies A.
        rel = f"{a}, who {p} {b}, {q} {c}." if lexical == "name" else f"{a} who {p} {b} {q} {c}."
        m = atom(w,a,c)
        return [row([rel], [world([x,m])], x, active(a,p,b), "embedded_fact"),
                row([rel], [world([x,m])], m, active(a,q,c), "matrix_fact"),
                row([rel], [world([x,m])], y, active(b,p,a), "relative_role_swap")]
    if category == "relative_object":
        rel = f"{b}, whom {a} {p}, {q} {c}." if lexical == "name" else f"{b} whom {a} {p} {q} {c}."
        m = atom(w,b,c)
        return [row([rel], [world([x,m])], x, active(a,p,b), "object_gap_fact"),
                row([rel], [world([x,m])], m, active(b,q,c), "matrix_fact"),
                row([rel], [world([x,m])], y, active(b,p,a), "gap_swap")]
    if category == "complement":
        scoped = atom(v,a,b,scope=(("believe",c),))
        nested = atom(v,a,b,scope=(("believe",d),("believe",c)))
        s = f"{c} believed that {a} {p} {b}."
        t = f"{d} believed that {c} believed that {a} {p} {b}."
        return [row([s], [world([scoped])], x, active(a,p,b), "belief_not_fact"),
                row([s], [world([scoped])], scoped, s, "belief_attributed"),
                row([s, active(a,p,b)], [world([scoped,x])], x, active(a,p,b), "external_evidence"),
                row([t], [world([nested])], scoped, s, "nested_not_attributed")]
    if category == "negation":
        n = denial(a,v,p,b)
        return [row([n], [world([], [x])], x, active(a,p,b), "explicit_negative"),
                row([active(c,q,d)], [world([z])], x, active(a,p,b), "missing_not_negative"),
                row([active(a,p,b), denial(b,v,p,a)], [world([x],[y])], y, active(b,p,a), "negation_direction"),
                row([active(a,p,b)], [world([x])], x, active(a,p,b), "affirmation")]
    if category == "ambiguity":
        # Discourse reference with explicit two-candidate indefinite demonstrative:
        # two enumerated legitimate completions; no hidden world is selected.
        # Coordination is unambiguous in the first premise.
        pre = [f"{a} and {b} arrived.", f"That person {p} {c}."]
        arrived = [atom("arrive",a,None), atom("arrive",b,None)]
        xa, xb = atom(v,a,c), atom(v,b,c)
        return [row(pre, [world(arrived+[xa]), world(arrived+[xb])], xa, active(a,p,c), "existential_reference"),
                row(pre + [active(a,p,c)], [world(arrived+[xa]), world(arrived+[xa,xb])], xa, active(a,p,c), "common_to_readings"),
                row(pre, [world(arrived+[xa]), world(arrived+[xb])], atom(v,d,c), active(d,p,c), "unknown_all_readings")]
    if category == "ditransitive":
        # Semantic agent/theme/recipient with an explicit transferable object.
        theme, recipient = ("a book" if lexical == "common_indefinite" else "the book"), b
        tr = atom("give",a,theme,recipient=recipient)
        rev = atom("give",a,theme,recipient=c)
        s1, s2 = f"{a} gave {b} {theme}.", f"{a} gave {theme} to {b}."
        return [row([s1], [world([tr])], tr, s2, "double_to_prepositional"),
                row([s2], [world([tr])], tr, s1, "prepositional_to_double"),
                row([s1], [world([tr])], rev, f"{a} gave {theme} to {c}.", "wrong_recipient")]
    raise ValueError(category)

def json_hash(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",",":")).encode()).hexdigest()

def write_jsonl(path, rows):
    with path.open("x", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n")

def generate(args):
    receipt = json.loads(args.freeze_receipt.read_text())
    required = {"engine_sha256","database_sha256","protocol_sha256","generator_sha256",
                "freeze_utc","durable_receipt_id","development_exposure_sha256"}
    if not required <= receipt.keys() or not all(receipt[k] for k in required):
        raise SystemExit("Missing durable independent freeze receipt fields")
    paths = {"engine_sha256": args.engine, "database_sha256": args.database,
             "protocol_sha256": Path(__file__).with_name("A6-EVALUATION.md"),
             "generator_sha256": Path(__file__),"development_exposure_sha256": args.development_exposure}
    for key, path in paths.items():
        if digest(path) != receipt[key]:
            raise SystemExit(f"Frozen fingerprint changed: {key}")
    if len(args.seed) != 64 or any(c not in "0123456789abcdef" for c in args.seed):
        raise SystemExit("Use a fresh externally generated 32-byte lowercase hex seed")
    rng = random.Random(int(args.seed, 16))
    inputs, gold, seen = [], [], set()
    for category in CATEGORIES:
        for i in range(120):
            for attempt in range(1000):
                rows = build_group(rng, category, i)
                keys = [json_hash([r["premise"],r["hypothesis"]]) for r in rows]
                if not any(k in seen for k in keys) and len(set(keys)) == len(keys):
                    seen.update(keys)
                    break
            else:
                raise RuntimeError("Insufficient unique groups; do not lower sample size post hoc")
            gid = hashlib.sha256(f"{args.seed}:{category}:{i}".encode()).hexdigest()[:20]
            for j,r in enumerate(rows):
                rid = f"{gid}-{j}"
                inputs.append({"id":rid,"premise":r["premise"],"hypothesis":r["hypothesis"]})
                gold.append({"id":rid,"category":category,"group":gid,
                             "variant":r["variant"],"lexical_stratum":r["lexical_stratum"],
                             "expected":expected(r["worlds"],r["query"]),
                             "query_atom":r["query"],
                             "worlds":[{"positive": sorted(pos,key=repr),"negative": sorted(neg,key=repr)}
                                       for pos,neg in r["worlds"]]})
    rng.shuffle(inputs)
    rng.shuffle(gold)
    args.output.mkdir(mode=0o700,parents=False,exist_ok=False)
    ip, gp = args.output/"inputs.jsonl", args.output/"gold.jsonl"
    write_jsonl(ip, inputs)
    write_jsonl(gp, gold)
    manifest = {"seed":args.seed, "freeze":receipt,"count":len(inputs),
                "groups":len(CATEGORIES)*120, "input_sha256":digest(ip),
                "gold_sha256":digest(gp), "labels":dict(collections.Counter(g["expected"] for g in gold))}
    (args.output/"manifest.json").write_text(json.dumps(manifest,indent=2,sort_keys=True)+"\n")
    print(json.dumps(manifest, sort_keys=True))

def read_rows(path):
    rows = {}
    for line in path.read_text().splitlines():
        obj = json.loads(line)
        if obj["id"] in rows:
            raise ValueError("Duplicate ID")
        rows[obj["id"]] = obj
    return rows

def normalized_keys(text):
    text = text.casefold()
    return {hashlib.sha256("".join(text.split()).encode()).hexdigest(),
            hashlib.sha256("".join(c for c in text if c.isalnum()).encode()).hexdigest()}

def screen(args):
    input_rows = read_rows(args.generated/"inputs.jsonl")
    gold = read_rows(args.generated/"gold.jsonl")
    if set(input_rows) != set(gold):
        raise ValueError("Input and gold IDs differ")
    ledger_sha = digest(args.ledger)
    if ledger_sha != "35b6c1d8b9686c76420a5a3fbf0e703a4d42043b38f0752de7a5d01363ad8180":
        raise ValueError("Not the preregistered cumulative A5 ledger")
    # Hash each premise separately, the full passage, hypothesis, and combined
    # pair. Hash all generated material before filtering, including rejected groups.
    row_keys, row_ids, all_text, all_ids = {}, {}, set(), set()
    for rid,row in input_rows.items():
        parts = row["premise"]
        texts = parts + [" ".join(parts), row["hypothesis"], " ".join(parts + [row["hypothesis"]])]
        keys = set().union(*(normalized_keys(t) for t in texts))
        rid_hash = hashlib.sha256(("idea-a6:"+rid).encode()).hexdigest()
        row_keys[rid], row_ids[rid] = keys, rid_hash
        all_text.update(keys)
        all_ids.add(rid_hash)
    with gzip.open(args.ledger,"rt") as f:
        ledger = json.load(f)
    # Intersect against small candidate sets, no unnecessary multi-million set copies.
    seen_text = all_text.intersection(ledger["text_sha256"])
    seen_ids = all_ids.intersection(ledger["id_sha256"])
    del ledger
    # Additional authored development inputs from A6 are immutable
    # pre-freeze evidence, not generated test data.
    development_sha=digest(args.development_exposure)
    manifest=json.loads((args.generated/"manifest.json").read_text())
    if development_sha!=manifest["freeze"]["development_exposure_sha256"]:
        raise ValueError("A6 development exposure delta differs from freeze")
    with gzip.open(args.development_exposure,"rt") as f:dev=json.load(f)
    seen_text.update(all_text.intersection(dev["text_sha256"]))
    seen_ids.update(all_ids.intersection(dev["id_sha256"]))
    rejected = {gold[rid]["group"] for rid in input_rows
                if row_keys[rid] & seen_text or row_ids[rid] in seen_ids}
    retained = {rid for rid,g in gold.items() if g["group"] not in rejected}
    by_cat = collections.defaultdict(set)
    for g in gold.values():
        by_cat[g["category"]].add(g["group"])
    stats = {k: {"total_groups":len(gs),"excluded_groups":len(gs & rejected),
                 "eligible_groups":len(gs - rejected)} for k,gs in sorted(by_cat.items())}
    total = sum(v["total_groups"] for v in stats.values())
    gate = len(rejected)/total <= .05 and all(v["excluded_groups"]/v["total_groups"] <= .10 for v in stats.values())
    args.output.mkdir(mode=0o700,parents=False,exist_ok=False)
    write_jsonl(args.output/"inputs.jsonl", [row for rid,row in input_rows.items() if rid in retained])
    write_jsonl(args.output/"gold.jsonl", [row for rid,row in gold.items() if rid in retained])
    with gzip.open(args.output/"exposure-delta.json.gz","wt") as f:
        json.dump({"source":"A6 all generated premises, hypotheses, pairs and namespaced IDs",
                   "text_sha256":sorted(all_text),"id_sha256":sorted(all_ids)},f,separators=(",",":"))
    report = {"ledger_sha256":ledger_sha,"development_exposure_sha256":development_sha,"groups_total":total,"groups_excluded":len(rejected),
              "groups_eligible":total-len(rejected),"rows_total":len(gold),
              "rows_eligible":len(retained),"novelty_gate":gate,"category_groups":stats,
              "rejected_group_ids":sorted(rejected),"input_sha256":digest(args.output/"inputs.jsonl"),
              "gold_sha256":digest(args.output/"gold.jsonl")}
    (args.output/"screen.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    print(json.dumps(report,sort_keys=True))

def score(args):
    gold, pred = read_rows(args.gold), read_rows(args.predictions)
    baseline_inputs = read_rows(args.inputs) if args.inputs else None
    if baseline_inputs is not None and set(baseline_inputs) != set(gold):
        raise ValueError("Baseline inputs and gold IDs differ")
    base_hits = collections.Counter()
    base_groups = collections.defaultdict(list)
    def bag(text):
        return collections.Counter(re.findall(r"[^\W_]+", text.casefold(), flags=re.UNICODE))
    if set(pred)-set(gold):
        raise ValueError("Unexpected prediction ID")
    groups, categories, strata, labels, crossed = (collections.defaultdict(list) for _ in range(5))
    confusion = collections.Counter()
    graph_n = graph_hit = 0
    for rid,g in gold.items():
        p = pred.get(rid,{}).get("label","missing")
        if p not in (*LABELS,"abstain","missing"):
            p = "invalid"
        hit = p == g["expected"]
        item = (hit,p,g["expected"])
        groups[g["group"]].append(item)
        categories[g["category"]].append(item)
        labels[g["expected"]].append(item)
        strata[g["lexical_stratum"]].append(item)
        crossed[g["category"]+" / "+g["lexical_stratum"]].append(item)
        confusion[g["expected"],p] += 1
        if baseline_inputs is not None:
            row = baseline_inputs[rid]
            hypotheses = bag(row["hypothesis"])
            guesses = {"always_unknown":"unknown", "always_entails":"entails",
                       "unordered_overlap":"entails" if any(bag(s)==hypotheses for s in row["premise"]) else "unknown"}
            for b,guess in guesses.items():
                correct = guess == g["expected"]
                base_hits[b] += correct
                base_groups[b,g["group"]].append(correct)
        # The adapter may return normalized worlds in the same schema; it must
        # derive them from parsed input alone. Exact graph comparison is separate
        # from entailment scoring and absence is counted as noncoverage.
        if "worlds" in pred.get(rid,{}):
            def normalize(ws):
                return sorted(json.dumps({k:sorted(v,key=repr) for k,v in w.items()},
                                         sort_keys=True) for w in ws)
            graph_n += 1
            graph_hit += normalize(g["worlds"]) == normalize(pred[rid]["worlds"])
    def aggregate(xs):
        n = len(xs)
        answered = [x for x in xs if x[1] in ("entails","contradicts")]
        relevant = [x for x in xs if x[2] in ("entails","contradicts")]
        return {"n":n,"accuracy":sum(x[0] for x in xs)/n,
                "decisive_coverage":len(answered)/n,
                "decisive_accuracy":sum(x[0] for x in answered)/len(answered) if answered else None,
                "resolved_case_recall":sum(x[0] for x in relevant)/len(relevant) if relevant else None}
    total = aggregate([x for xs in groups.values() for x in xs])
    report = {"overall":total,"graph_exact_all":graph_hit/len(gold),"graph_coverage":graph_n/len(gold),"groups_all_correct":sum(all(x[0] for x in xs) for xs in groups.values())/len(groups),
              "categories":{k:aggregate(v) for k,v in sorted(categories.items())},
              "lexical_strata":{k:aggregate(v) for k,v in sorted(strata.items())},
              "category_by_stratum":{k:aggregate(v) for k,v in sorted(crossed.items())},
              "labels":{k:aggregate(v) for k,v in sorted(labels.items())},
              "confusion":{f"{k[0]}->{k[1]}":v for k,v in sorted(confusion.items())}}
    if baseline_inputs is not None:
        report["baselines"] = {b:{"accuracy":base_hits[b]/len(gold),
                                    "groups_all_correct":sum(all(xs) for (bb,_),xs in base_groups.items() if bb==b)/len(groups)}
                                for b in ("always_unknown","always_entails","unordered_overlap")}
    print(json.dumps(report,indent=2,sort_keys=True))

def main():
    parser = argparse.ArgumentParser()
    subs = parser.add_subparsers(dest="cmd", required=True)
    g = subs.add_parser("generate")
    for flag in ("freeze-receipt","engine","database","development-exposure","output"):
        g.add_argument("--"+flag, type=Path, required=True)
    g.add_argument("--seed",required=True)
    q = subs.add_parser("screen")
    for flag in ("generated","ledger","development-exposure","output"):
        q.add_argument("--"+flag,type=Path,required=True)
    s = subs.add_parser("score")
    s.add_argument("--gold", type=Path, required=True)
    s.add_argument("--predictions", type=Path, required=True)
    s.add_argument("--inputs", type=Path)
    args = parser.parse_args()
    {"generate":generate,"screen":screen,"score":score}[args.cmd](args)

if __name__ == "__main__":
    main()
