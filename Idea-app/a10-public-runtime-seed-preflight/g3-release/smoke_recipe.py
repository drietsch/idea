"""Fresh authored, query-only fixtures. No Store access or output-derived label."""
from closure import *
from dataclasses import dataclass

def request(raw,ld,extent=None):return {'question':raw,'scope':{'ledger':ld,'world':ld,'extent':extent}}
PT={'kind':'point_ticks','ticks':['t0','t1','t2']}
def extent(id,start,end):return {'kind':'interval','interval_id':id,'start':start,'end':end}
def point_case(i,raw,w):
    f=point_fixture(w,f'seed-g3-p{i:02}',True)
    return f,request(raw,f.id,PT),label_point(raw,w),'conditional_executable_consensus'
def interval_case(i,raw,w,complete=True):
    f=interval_fixture(w,f'seed-g3-z{i:02}',4,(0,3),True,complete)
    return f,request(raw,f.id,extent('seed-watch-scope',0,3)),label_interval(raw,w,4,0,3)if complete else None,'conditional_executable_consensus'if complete else'abstain_unresolved_evidence'
def two_windows():
    # One member. Exact endpoint occupancy at 0/4/8; early window has
    # no attested coverage. Late has leave @6 and return @8 and exact
    # independent complete attestation. Distinct scopes share same alias.
    ld='seed-g3-two-windows';f=Fixture(ld,INTERVAL_ATTEST);o=ld+'-o0';klass,place,aliases=alias_set(False)
    m={'ledger':ld,'world':ld,'objects':[o],'classes':[klass],'places':[OTHER,place],'clock':[0,8],
       'intervals':[{'id':'seed-g3-early','start':0,'end':4},{'id':'seed-g3-late','start':4,'end':8}],
       'aliases':aliases+[{'kind':'interval','id':s,'text':'window'}for s in ('seed-g3-early','seed-g3-late')]}
    f.manifest=m;f.interval_payload({'schema':'a9z-interval-manifest-v1','manifest':m})
    f.interval_payload({'schema':'a9z-class-cell-v1','world':ld,'object':o,'class':klass,'member':True})
    samples={}
    for i in (0,4,8):
        for site in (OTHER,place):samples[i,site]=f.interval_payload({'schema':'a9z-site-sample-v1','world':ld,'object':o,'site':site,'time':i,'present':site==place})
    transitions=[f.interval_payload({'schema':'a9z-directed-transition-v1','world':ld,'object':o,'from':a,'to':b,'time':i})for i,a,b in ((6,place,OTHER),(8,OTHER,place))]
    f.interval_payload({'schema':'a9z-complete-transition-log-v1','world':ld,'object':o,'places':[OTHER,place],'interval':'seed-g3-late','start':4,'end':8,'start_site':place,'end_site':place,'start_sample_record':samples[4,place],'end_sample_record':samples[8,place],'transition_records':transitions})
    return f,request(NEW,ld,None)

def corrected_transition(f):
    """Same event correction attests absence at the formerly witnessed late
    departure. Existing positive completeness certificate becomes invalid;
    no repaired absence-of-excursion claim supplied."""
    import copy
    f=copy.deepcopy(f)
    old=next(i for i,r in enumerate(f.records)if 'Observed'in r and r['Observed']['event']['predicate']=='a9z-directed-transition'and r['Observed']['event']['time']=='tick-06')
    original=f.records[old]['Observed']
    payload=json.loads(f.artifacts[original['artifact_digest']]['value']['payload'])
    payload['schema']='a9z-directed-transition-absence-v1'
    record=len(f.records);f.interval_payload(payload);replacement=f.records[-1]['Observed'];artifact=f.artifacts[replacement['artifact_digest']]['value']
    reason='fresh authored correction: directed departure not witnessed at tick six'
    f.records.append({'Supersession':{'old':old,'replacement':record,'reason':reason}})
    mutation={'op':'correct','old':old,'reason':reason,'replacement':replacement,'artifact':artifact}
    return f,mutation

def design():
    cases=[point_case(i,raw,w)for i,(raw,w)in enumerate(zip(X_HOLD+Y_HOLD,((13,),(15,),(10,),(12,),(15,),(13,),(8,),(10,))))]
    cases+=[interval_case(8,Z_HOLD[0],(29,)),interval_case(9,Z_HOLD[1],(31,)),interval_case(10,Z_HOLD[2],(29,)),interval_case(11,Z_HOLD[1],(31,),False)]
    ambiguity,q=two_windows()
    require(len(cases)==12 and sum(a is True for f,q,a,s in cases)==6 and sum(a is None for f,q,a,s in cases)==1,'fixed A10 smoke denominator')
    return cases,ambiguity,q
if __name__=='__main__':
    cases,a,q=design();print([(r['question'],v,s)for f,r,v,s in cases]);print(a.view()['revision'],q)
