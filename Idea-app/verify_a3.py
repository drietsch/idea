"""Independent finite A3 certificate/evidence verifier, no engine imports.
The A3 JSON is private generated evidence, not checked into public source.
"""
import argparse,itertools,json,collections
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("evidence",type=Path)
p.add_argument("--out",type=Path)
a=p.parse_args()
r=json.loads(a.evidence.read_text())
obs=r["training_world"]["objects"]
held=r["held_world"]["objects"]
def canonical(atom):
    k,fields=next(iter(atom.items()))
    return (fields["field"],k,fields.get("value",fields.get("bound")))
def bare(p):return tuple(sorted(canonical(a)for a in p))
def outcome(program,object_):
    result=True
    for field,kind,value in program:
        actual=object_.get(field)
        if actual is None:result=None;continue
        if kind=="Eq":test=actual==value
        elif kind=="AtMost":test=int(actual)<=value
        elif kind=="Greater":test=int(actual)>value
        else:raise AssertionError(kind)
        if not test:return False
    return result
groups=[]
for field in sorted({f for entity in obs.values() for f in entity}):
    values=sorted({entity[field]for entity in obs.values() if entity.get(field) is not None})
    try:
        ns=sorted({int(v)for v in values})
        atoms=[(field,k,cut)for cut in ns[:-1]for k in ["AtMost","Greater"]]
    except ValueError:
        atoms=[(field,"Eq",v)for v in values]
    if atoms:groups.append(atoms)
universe={()}
for n in [1,2,3]:
    for g in itertools.combinations(groups,n):
        universe.update(tuple(sorted(x))for x in itertools.product(*g))
def oracle(label,o):
    h=o["enclosure"]=="yes"
    u=o["purpose"]
    n=int(o["area"])
    return {"building":h,"house":h and u=="home","cabin":h and u=="home" and o["material"]=="timber",
            "office":h and u=="work","small house":h and u=="home" and n<=60,
            "small office":h and u=="work" and n<=120,"small structure":h and n<=120}[label]
label_for={}
for idx,x in enumerate(r["lessons"]):
    for mode in ["active","passive"]:label_for[f"a3-{mode}-{idx}"]=x["label"]
groups=collections.defaultdict(list)
for e in r["training_feedback"]:groups[e["lesson"]].append(e)
choices=0
for id,events in groups.items():
    label=label_for[id];candidates=set(universe);queried=set()
    # Precompute actual truth table independently to make exhaustive
    # minimax validation cheap; the learner does not receive this table.
    pred={k:{p:outcome(p,v)for p in universe}for k,v in obs.items()}
    for e in events:
        q=e["asked"];k=q["entity"];f=obs[k];assert q["facts"]==f and e["before"]==len(candidates)
        assert e["answer"]==oracle(label,f)
        available=sorted(set(obs)-queried)
        def score(z):
            ys=sum(pred[z][x] is True for x in candidates)
            ns=sum(pred[z][x] is False for x in candidates)
            return min(ys,ns),ys+ns,ys,ns
        want=max(available,key=lambda z:score(z)[:2])if e["active"]else available[0]
        assert k==want,(id,k,want)
        _,_,ys,ns=score(k)
        assert q["candidate_true"]==ys and q["candidate_false"]==ns and q["candidate_unknown"]==len(candidates)-ys-ns
        candidates={p for p in candidates if pred[k][p] is None or pred[k][p]==e["answer"]}
        queried.add(k);choices+=1
    assert len(candidates)==1
    x=next(x for x in r["lessons"]if x["label"]==label)
    assert next(iter(candidates))==bare(x["active"]["definition"])
    assert next(iter(candidates))==bare(x["passive"]["definition"])
defs={x["label"]:bare(x["active"]["definition"])for x in r["lessons"]}
for row in r["held_results"]:
    q=held[row["entity"]]
    assert row["expected"]==oracle(row["label"],q)==outcome(defs[row["label"]],q)==row["actual"]
checked_atoms=0
for e in r["relations"]:
    if e["answer"] is not True:continue
    child,parent=e["child"],e["parent"]
    pairs=[tuple(map(canonical,p))for p in e["certificate"]]
    assert set(p for _,p in pairs)==set(defs[parent])
    for c,p in pairs:
        assert c in defs[child]and c[0]==p[0]and c[1]==p[1]
        assert ((c[1]=="Eq" and c[2]==p[2])or(c[1]=="AtMost" and c[2]<=p[2])or(c[1]=="Greater"and c[2]>=p[2]))
        checked_atoms+=1
    assert all(not oracle(child,v)or oracle(parent,v)for v in held.values())
summary={"candidate_universe":len(universe),"verified_attention_and_feedback":choices,"held_memberships":len(r["held_results"]),"verified_certificate_atoms":checked_atoms,"verified_concepts":len(defs)}
print(json.dumps(summary,indent=2))
if a.out:a.out.write_text(json.dumps(summary,indent=2)+"\n")
