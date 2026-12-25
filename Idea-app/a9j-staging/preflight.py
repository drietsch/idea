#!/usr/bin/env python3
"""Independent authored A9j grammar feasibility preflight.

No human-language corpus, held-out rows, framework scores or target AST gold.
Ten explicitly authored operational controllers are development controls only.
This script independently computes finite behavior classes from typed grammar
primitives, not from a fixed named quantifier list.
"""
import itertools,json

def universe_pool():
    worlds=[]
    for n in range(1,5):
        for code in range(4**n):
            k=code;r=s=0
            for i in range(n):
                bits=k%4;k//=4
                if bits&1:r|=1<<i
                if bits&2:s|=1<<i
            worlds.append(((1<<n)-1,r,s))
    return worlds
def sig(w):
    u,r,s=w
    return ((u&~(r|s)).bit_count(),(r&~s).bit_count(),(s&~r).bit_count(),(r&s).bit_count())
def controller(name,w):
    _,b,c,d=sig(w)
    return {
        "all_pass":b==0,
        "any_pass":d>0,
        "no_overlap":d==0,
        "has_failed_member":b>0,
        "all_nonempty":b==0 and d>0,
        "exactly_one_pass":d==1,
        "mixed_required":b>0 and d>0,
        "two_pass_and_failure":d>=2 and b>0,
        "both_overlap_and_external_scope":d>0 and c>0,
        "one_or_no_failure":d==1 or b==0,
    }[name]
PROFILES=["all_pass","any_pass","no_overlap","has_failed_member","all_nonempty","exactly_one_pass",
          "mixed_required","two_pass_and_failure","both_overlap_and_external_scope","one_or_no_failure"]
def main():
    worlds=universe_pool();V=range(3)
    sets=[("v",i) for i in V]+[(op,i,j) for op in ("cap","cup") for i,j in itertools.combinations(V,2)]+[("diff",i,j) for i in V for j in V if i!=j]
    def set_value(e,w):
        if e[0]=="v":return w[e[1]]
        a,b=w[e[1]],w[e[2]]
        return a&b if e[0]=="cap" else a|b if e[0]=="cup" else a&~b
    terms=[("card",e) for e in sets]+[("lit",x) for x in range(3)]
    values={t:[t[1] if t[0]=="lit" else set_value(t[1],w).bit_count() for w in worlds] for t in terms}
    literals=set();atom_syntax=literal_syntax=literal_nodes=0;mask=(1<<len(worlds))-1
    def term_nodes(t):return 1 if t[0]=="lit" else 2 if t[1][0]=="v" else 4
    for a,b in itertools.combinations(terms,2):
        if a[0]==b[0]=="lit":continue
        atom_nodes=1+term_nodes(a)+term_nodes(b)
        atom_syntax+=3;literal_syntax+=6;literal_nodes+=3*(2*atom_nodes+1)
        for z in [sum((x==y)<<i for i,(x,y) in enumerate(zip(values[a],values[b]))),
                  sum((x>y)<<i for i,(x,y) in enumerate(zip(values[a],values[b]))),
                  sum((x<y)<<i for i,(x,y) in enumerate(zip(values[a],values[b])))]:
            literals.update([z,mask^z])
    behaviors=set(literals);composites=0
    for a,b in itertools.combinations(literals,2):
        behaviors.update([a&b,a|b]);composites+=2
    signatures={}
    for i,w in enumerate(worlds):signatures.setdefault(sig(w),[]).append(i)
    controls=[]
    for name in PROFILES:
        target=sum(bool(controller(name,w))<<i for i,w in enumerate(worlds))
        surviving=list(behaviors);obs={};probes=0
        while surviving:
            both=True in obs.values() and False in obs.values()
            empty=any(worlds[i][1]==0 for i in obs)
            if len(surviving)==1 and both and empty and len(obs)>=2:break
            available=sorted(i for ids in signatures.values() for i in [next((i for i in ids if i not in obs),None)] if i is not None)
            if not available:break
            probes+=len(available)*len(surviving)
            if len(surviving)>1:
                scores=[]
                for i in available:
                    c=sum((b>>i)&1 for b in surviving)
                    scores.append((min(c,len(surviving)-c),-i))
                gain,neg_i=max(scores);i=-neg_i
                if not gain:break
            elif not empty:i=next(i for i in available if worlds[i][1]==0)
            elif not both:
                truth_needed=not (True in obs.values())
                i=next(i for i in available if bool((surviving[0]>>i)&1)==truth_needed)
            else:i=available[0]
            t=bool((target>>i)&1);obs[i]=t
            surviving=[b for b in surviving if bool((b>>i)&1)==t]
        controls.append({"profile":name,"in_finite_catalog":target in behaviors,"literal_behavior":target in literals,
                         "active_confirmation_observations":len(obs),"surviving_behaviors":len(surviving),
                         "complete_partition_probes":probes})
    result={"authored_development_only":True,"new_independent_evaluation":False,"worlds":len(worlds),
            "membership_signatures":len(signatures),"set_syntax":len(sets),"nat_syntax":len(terms),
            "atom_syntax":atom_syntax,"literal_syntax":literal_syntax,"literal_behavior_classes":len(literals),
            "representative_composites":composites,"generated_catalog_forms":literal_syntax+composites,
            "finite_behavior_classes":len(behaviors),"literal_node_steps_two_evaluators":literal_nodes*len(worlds)*2,
            "direct_composition_boolean_checks":composites*len(worlds),"controls":controls}
    assert tuple(result[k] for k in ["worlds","membership_signatures","set_syntax","nat_syntax","atom_syntax","literal_syntax",
        "literal_behavior_classes","representative_composites","generated_catalog_forms","finite_behavior_classes",
        "literal_node_steps_two_evaluators","direct_composition_boolean_checks"])==(340,69,15,18,450,900,182,32942,33842,17496,4847040,11200280)
    assert all(x["in_finite_catalog"] and x["surviving_behaviors"]==1 and x["complete_partition_probes"]<5_000_000 for x in controls)
    assert all(not x["literal_behavior"] for x in controls[6:])
    print(json.dumps(result,indent=2))
if __name__=="__main__":main()
