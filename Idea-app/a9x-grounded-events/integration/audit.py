#!/usr/bin/env python3
"""Independent exhaustive behavior and attention verifier over frozen scenes.
Program truth vectors come from independently replayed actual procedure receipts;
no program is chosen according to English strings or presumed semantic labels.
"""
from teacher import TRAIN,TEST,canonical,digest
from itertools import product
MASKS=tuple(product((-1,0,1),repeat=3))

def program_table(operator):
    row=operator['table']
    assert len(row)==14 and all(type(x) is bool for x in row),operator['id']
    return {(r,n):row[sum(k+1 for k in range(1,r))+n] for r in range(1,5) for n in range(r+1)}

def predict(mask,table,world):
    r=[x for x in world if x&8]
    if not r:return None
    n=0
    for x in r:
        k=True
        for i,v in enumerate(mask):
            if v!=0 and (bool(x&(1<<i)) != (v>0)):k=False;break
        if k:n+=1
    return table[len(r),n]

class IndependentAudit:
    def __init__(self,operators):
        ids=[x['id'] for x in operators];assert len(ids)==len(set(ids)) and len(ids)>0
        self.tables={op['id']:program_table(op) for op in operators}
        self.all=[(mask,id) for mask,id in product(MASKS,sorted(ids))]
        self.vectors={c:tuple(predict(c[0],self.tables[c[1]],w)for w in TRAIN)for c in self.all}
        self.alive=list(self.all);self.seen=set();self.rows=[]
    def choice(self):
        groups=set(self.vectors[c] for c in self.alive)
        candidates=[]
        for idx,w in enumerate(TRAIN):
            if idx in self.seen:continue
            yes=sum(vector[idx] for vector in groups);score=min(yes,len(groups)-yes)
            if score:candidates.append((-score,idx))
        if not candidates:return None
        sc,idx=min(candidates);return {'index':idx,'world':TRAIN[idx],'score':-sc,'groups':len(groups),'remaining_raw':len(self.alive)}
    def observe(self,index,truth):
        proposal=self.choice();assert proposal is not None and proposal['index']==index,(proposal,index)
        assert truth in (True,False,None)
        before=len(self.alive);self.seen.add(index)
        if truth is not None:self.alive=[c for c in self.alive if self.vectors[c][index]==truth]
        assert self.alive,self.rows
        self.rows.append({'index':index,'truth':truth,'before':before,'after':len(self.alive),'groups_before':proposal['groups']})
    def predict(self,world):
        values={predict(mask,self.tables[id],world) for mask,id in self.alive}
        return next(iter(values)) if len(values)==1 else None
    def seal(self):
        return {'raw_after':len(self.alive),'behavior_classes_after':len(set(self.vectors[c] for c in self.alive)),'candidate_digest':digest(self.alive),'independent_history':self.rows,'history_digest':digest(self.rows)}
