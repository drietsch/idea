#!/usr/bin/env python3
"""Independent authored finite role oracle; no learner/candidate imports."""
import itertools,json,pathlib
P=list(itertools.permutations(range(3)))
def select(vectors,truth):
    alive=list(range(len(vectors)));log=[];seen=set()
    while True:
        classes={vectors[i]for i in alive};scores=[]
        for j in range(len(truth)):
            if j in seen:continue
            yes=sum(v[j]is True for v in classes);no=sum(v[j]is False for v in classes)
            scores.append((min(yes,no),j))
        best=max((s for s,j in scores),default=0)
        if best:j=next(j for s,j in scores if s==best)
        else:
            missing=[b for b in (False,True)if b not in [y for _,y in log]]
            found=[j for b in missing for j in range(len(truth))if j not in seen and all(v[j]is b for v in classes)]
            if not found:break
            j=found[0]
        y=truth[j];seen.add(j);log.append((j,y))
        alive=[i for i in alive if vectors[i][j]is None or vectors[i][j]is y]
        assert alive
    return {"selected":log,"survivors":alive,"classes":len({vectors[i]for i in alive})}
def event_truth(events,args,same):
    if same:return args in events
    return all(arg in {e[i]for e in events}for i,arg in enumerate(args))
def main():
    # 2 identity-equivalent direct concepts, 6 permutations each.
    dv=[tuple(p==q for q in P)for c in range(2)for p in P]
    ds=select(dv,[i==4 for i in range(6)])
    # 6 single-event ordered worlds plus one pooled-only contrast.
    scenes=[((0,1,2),[q])for q in P]+[((0,1,0),[(0,0,1),(1,1,0)])]
    ev=[tuple(event_truth(events,tuple(slots[i]for i in p),same)for slots,events in scenes)for same in(True,False)for p in P]
    es=select(ev,[i==0 for i in range(7)])
    # Exhaustive independent 2-event/2-entity ordered tuples. Direct bool
    # sets, no Rust unknown or matcher details. Numeric order contract.
    triples=list(itertools.product(range(2),repeat=3));bits=[]
    for e0,e1,args,same in itertools.product(triples,triples,triples,(True,False)):
        bits.append("1"if event_truth([e0,e1],args,same)else"0")
    result={"scope":"authored_simulator_only","direct":ds,"event":es,"event_exhaustive":{"rows":len(bits),"true":bits.count("1"),"false":bits.count("0"),"bits":"".join(bits)}}
    p=pathlib.Path(__file__).with_name("AUTHORED-ORACLE.json")
    p.write_text(json.dumps(result,sort_keys=True,separators=(",",":")))
    # Separate plain bit vector is used by standalone Rust test without serde.
    p.with_name("AUTHORED-EVENT-BITS.txt").write_text(result["event_exhaustive"]["bits"]+"\n")
    print(json.dumps({k:v if k!="event_exhaustive"else{k2:v2 for k2,v2 in v.items()if k2!="bits"}for k,v in result.items()}))
if __name__=="__main__":main()
