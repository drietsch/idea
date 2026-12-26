"""Source-only independent A12 prospective fixture denominator. No Store,
corpus, private annotation, learner or candidate import. The fixed authored
synthetic domains are tiny enough for exact exhaustive completion checks.
This is a mathematical reference, not the actual IDEA application.
"""
from itertools import product
from collections import Counter
import hashlib,json,argparse
from pathlib import Path
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def status(out):
    vals=set(out)
    assert vals
    return next(iter(vals))if len(vals)==1 else None
class Family:
    def __init__(self,name):self.name=name;self.rows=0;self.counts=Counter();self.hash=hashlib.sha256();self.contrast=0
    def add(self,case,values):
        for i,v in enumerate(values):
            assert type(v)is bool or v is None
            self.rows+=1;self.counts['unknown'if v is None else'true'if v else'false']+=1
            self.hash.update(canon([case,i,v])+b'\n')
        if len(values)==2 and all(type(v)is bool for v in values)and values[0]!=values[1]:self.contrast+=1
    def report(self):return {'name':self.name,'rows':self.rows,'outcomes':dict(self.counts),'distinct_truth_pair_count':self.contrast,'ordered_rows_sha256':self.hash.hexdigest()}
def table(arity):
    tuples=list(product(range(2),repeat=arity));return tuples,{t:i for i,t in enumerate(tuples)}
def binary():
    f=Family('directed_binary_order');targets,idx=table(2)
    for model in product((False,True),repeat=4):
        for t in targets:f.add([model,t],[model[idx[t]],model[idx[t[::-1]]]])
    assert f.rows==128 and f.counts=={'true':64,'false':64}and f.contrast==16
    return f
def ternary():
    f=Family('ordered_ternary_swap_last_two');targets,idx=table(3)
    for model in product((False,True),repeat=8):
        for a,b,c in targets:f.add([model,(a,b,c)],[model[idx[a,b,c]],model[idx[a,c,b]]])
    assert f.rows==4096 and f.counts=={'true':2048,'false':2048}and f.contrast==512
    return f
def events():
    f=Family('same_event_vs_pooled_roles');targets=list(product(range(2),repeat=3))
    for world in product(targets,repeat=2):
        for target in targets:
            same=target in world
            pooled=all(any(event[role]==target[role]for event in world)for role in range(3))
            assert not same or pooled
            f.add([world,target],[same,pooled])
    assert f.rows==1024 and f.contrast>0
    return f
def completions(partial):
    return product(*( (False,True)if state is None else(state,)for state in partial))
def partial_quantifier(arity):
    n=2**arity;f=Family('partial_%s_quantifier'%('binary'if arity==2 else'ternary'))
    for partial in product((None,False,True),repeat=n):
        models=list(completions(partial))
        v=[status(any(m)for m in models),status(all(m)for m in models)]
        analytical=[True if True in partial else None if None in partial else False,False if False in partial else None if None in partial else True]
        assert v==analytical
        f.add(partial,v)
    expected=2*3**n;two=2**n
    assert f.rows==expected and f.counts=={'true':3**n-two+1,'false':3**n-two+1,'unknown':2*(two-1)}
    return f
def correlated():
    f=Family('correlated_repeated_atom_boolean')
    for partial in product((None,False,True),repeat=4):
        models=list(completions(partial))
        for i in range(4):
            v=[status(m[i]or not m[i]for m in models),status(m[i]and not m[i]for m in models)]
            assert v==[True,False];f.add([partial,i],v)
    assert f.rows==648 and f.counts=={'true':324,'false':324}
    return f
def run():
    fs=[binary(),ternary(),events(),partial_quantifier(2),correlated(),partial_quantifier(3)]
    reports=[f.report()for f in fs];total=sum(r['rows']for r in reports);assert total==19180
    return {'schema':'idea-a12-prospective-authored-finite-oracle-v1','whole_denominator':total,'families':reports,'unique_source_authored_fixture':True,'native_store_invoked':False,'candidate_invoked':False,'private_human_corpus_accessed':False,'independent_human_evaluation':False,'world_authentication_claim':False,'finite_domain_only':True}
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path);a=p.parse_args();r=run()
    if a.output:
        with a.output.open('xb')as f:f.write(canon(r))
    print(canon(r).decode())
