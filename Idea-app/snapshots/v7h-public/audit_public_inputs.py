#!/usr/bin/env python3
"""Independent review of only freshly generated public A9h record delta.

Input is private record-diff receipt from the public-only read-only Rust auditor.
No raw examples, source graph payloads, or strings are emitted, only aggregate counts.
"""
import argparse, collections, hashlib, json, pathlib, re
BASE='900fecc422743dc89234e9f4bf0519fcfb99589229beb921de8ef6388fad70c0'
FINAL='1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181'
PREFIX='quantifier-program:'
FAMILIES=['forall_restrictor_implies_scope','exists_restrictor_and_scope','no_intersection','exists_restrictor_and_not_scope','nonempty_forall','exactly_one_intersection']
PROFILES={'a':('all_pass',FAMILIES[0],3),'b':('any_pass',FAMILIES[1],4),'c':('no_overlap',FAMILIES[2],3),'d':('has_failed_member',FAMILIES[3],3)}
SOURCE_ASSUMPTION='caller attests the operational generator is in the declared finite candidate domain; this is not a theorem about language'
# Exact strings from reviewed authored controller/runtime schemas. Only exact
# typed IDs and SHA-256 values may extend this literal list.
REVIEWED=set("""ACQUIRED_FROM_INQUIRY IN_QUANTIFIER_INQUIRY IdeaQuantifierProgramInquiry
IdeaQuantifierProgramObservation IdeaQuantifierProgramPolicy LAST_ACTIVATION_OBSERVATION
PREVIOUS_OBSERVATION R S a9h-six-set-programs-v1 activation_requires active
active_evidence_sha256 all_pass and any_pass arg at_least_two_distinct_confirmed_worlds
both_truth_outcomes candidate_definitions candidate_domain_sha256 cardinality cardinality_equals
closed_hypothesis_domain_attested complete_R_membership complete_S_membership complete_membership
complete_world_attested confirm_empty_restrictor confirmed_empty_restrictor
confirmed_empty_restrictor_worlds confirmed_false_worlds confirmed_true_worlds confirmed_worlds
contradictory_worlds controlled_simulator difference distinguish empty exactly_one_intersection
exists_restrictor_and_not_scope exists_restrictor_and_scope experiment experiment_count
experiment_id experiment_pool_sha256 family finite_complete_set_world_v1 finite_nonempty_universe
forall_restrictor_implies_scope guaranteed_elimination has_failed_member history_sha256
human_semantics_acquired hypothesis_domain_version id idea-a9h-quantifier-spec-v1
independent_acquisition_replay intersection items key kind left links measurement_id mode
no_intersection no_overlap no_unresolved_same_world_conflict nonempty nonempty_forall
op operational_domain operator-a operator-b operator-c operator-d operator_symbol pool_max_universe
predicted_false predicted_true previous_history_sha256 profile program program_domain program_sha256
q0 q1 raw_english_mapping_acquired request request_sha256 restrictor right schema scope selection
set_difference set_intersection source source_assumption spec supersedes supplied_primitives support
surviving_space_sha256 symbolic_not_neural through_events truth unique_surviving_family
universe unknown_worlds value version world world_commitment world_sha256""".split()) | {SOURCE_ASSUMPTION}
def canon(x,sort=True):return json.dumps(x,ensure_ascii=False,sort_keys=sort,separators=(',',':')).encode()
def sha(x,sort=True):return hashlib.sha256(canon(x,sort)).hexdigest()
def ck(v,msg):
    if not v:raise ValueError(msg)
def pred(f,w):
    # Independent cardinality/direct-membership oracle.
    r=len(w['restrictor']); passed=sum(e in w['scope'] for e in w['restrictor'])
    return [passed==r,passed>0,passed==0,passed<r,r>0 and passed==r,passed==1][FAMILIES.index(f)]
def pool():
    out=[]
    for n in range(1,4):
        u=[f'q{i}' for i in range(n)]
        for code in range(4**n):
            w={'universe':u,'restrictor':[e for i,e in enumerate(u) if (code//4**i)&1],'scope':[e for i,e in enumerate(u) if (code//4**i)&2],'complete_membership':True}
            out.append({'id':'setworld-'+sha(w,False)[:32],'world':w})
    return out
def strings(x):
    if isinstance(x,str): yield x
    elif isinstance(x,list):
        for v in x:yield from strings(v)
    elif isinstance(x,dict):
        for k,v in x.items():yield k;yield from strings(v)
def support(obs):
    return {'confirmed_worlds':len(obs),'confirmed_true_worlds':sum(t for w,t in obs),'confirmed_false_worlds':sum(not t for w,t in obs),'confirmed_empty_restrictor_worlds':sum(not w['restrictor'] for w,t in obs),'unknown_worlds':0,'contradictory_worlds':0}
def active(s,obs,p):
    sup=support(obs)
    if len(s)>1:kind='distinguish'
    elif not sup['confirmed_empty_restrictor_worlds']:kind='confirm_empty_restrictor'
    elif not sup['confirmed_true_worlds'] or not sup['confirmed_false_worlds']:kind='confirm_both_outcomes'
    elif sup['confirmed_worlds']<2:kind='confirm_distinct_worlds'
    else:return None
    best=None
    for e in p:
        w=e['world']
        if any(w==ow for ow,t in obs):continue
        y=[f for f in s if pred(f,w)];n=[f for f in s if not pred(f,w)];g=min(len(y),len(n))
        useful={'distinguish':g>0,'confirm_empty_restrictor':not w['restrictor'],'confirm_both_outcomes':(not sup['confirmed_true_worlds'] and bool(y)) or (not sup['confirmed_false_worlds'] and bool(n)),'confirm_distinct_worlds':True}[kind]
        if useful and (best is None or g>best['guaranteed_elimination']):
            best={'kind':kind,'experiment':e,'guaranteed_elimination':g,'predicted_true':y,'predicted_false':n,'surviving_space_sha256':sha(s)}
    return best
def main():
    a=argparse.ArgumentParser(description=__doc__);a.add_argument('diff',type=pathlib.Path);a.add_argument('out',type=pathlib.Path);a.add_argument('--exposure',type=pathlib.Path);a=a.parse_args();d=json.loads(a.diff.read_text())
    ck(d['base']['records']==2272 and d['base']['logical_sha256']==BASE,'base mismatch')
    ck(d['final']['records']==2293 and d['final']['logical_sha256']==FINAL,'derived hash mismatch')
    ck(all(d[k] for k in ('all_prior_committed_payloads_equal','all_prior_committed_raw_payload_bytes_equal','all_physical_record_nodes_committed','all_provenance_edges_exact')),'exact graph diff not verified')
    r=d['added_records'];ck(len(r)==21,'unexpected record count')
    ck(d['added_record_kinds']=={'IdeaQuantifierProgramInquiry':4,'IdeaQuantifierProgramObservation':13,'IdeaQuantifierProgramPolicy':4},'kinds mismatch')
    p=pool();ck(len(p)==84 and len({e['id'] for e in p})==84,'pool uniqueness')
    generated=set();scope=set();seen=set();total=0
    for c,(profile,family,n) in PROFILES.items():
        root=PREFIX+'a9h-opaque-'+c;inquiry=r[root];seen.add(root);ck(inquiry['kind']=='IdeaQuantifierProgramInquiry' and inquiry['links']=={},'inquiry record kind')
        q=inquiry['value']
        ck(q['spec']=={'schema':'idea-a9h-quantifier-spec-v1','operator_symbol':'operator-'+c,'closed_hypothesis_domain_attested':True,'operational_domain':'finite_complete_set_world_v1'},'unexpected operational spec')
        ck(q['experiment_count']==84 and q['experiment_pool_sha256']==sha(p,False),'experiment pool differs from independent enumeration')
        ck([x['family'] for x in q['candidate_definitions']]==FAMILIES and q['candidate_domain_sha256']==sha(q['candidate_definitions']),'declared family domain')
        ck(all(q[k] is False for k in ('human_semantics_acquired','raw_english_mapping_acquired','world_commitment')),'unearned language/world commitment')
        measurements=[];survivors=FAMILIES.copy()
        for i in range(n):
            key=f'{root}:obs:{i:08}';generated.add(key);seen.add(key);rec=r[key];v=rec['value'];world=v['world'];truth=v['truth']
            ck(rec['kind']=='IdeaQuantifierProgramObservation' and v['key']==key and v['mode']=='active' and v['supersedes'] is None,'unexpected observation')
            ck(v['source']=={'kind':'controlled_simulator','measurement_id':f'sim-{i:08}','complete_world_attested':True,'profile':profile},'not authored controlled simulator')
            ck(v['request']=={'experiment_id':v['selection']['experiment']['id'],'source':v['source'],'truth':truth},'request mismatch')
            ck(v['request_sha256']==sha(v['request']),'request digest mismatch')
            ck(type(truth) is bool and truth==pred(family,world),'independent controlled truth differs')
            ck(world['complete_membership'] is True and v['world_sha256']==sha({k:world[k] for k in ('universe','restrictor','scope','complete_membership')},False),'canonical world digest')
            best=active(survivors,measurements,p);ck(best is not None and all(v['selection'][k]==x for k,x in best.items()),'independent maximin/confirmation mismatch')
            ck(world==best['experiment']['world'],'selection world differs')
            ck(rec['links']==({'IN_QUANTIFIER_INQUIRY':root}|({'PREVIOUS_OBSERVATION':f'{root}:obs:{i-1:08}'} if i else {})),'observation provenance link mismatch')
            measurements.append((world,truth));survivors=[f for f in survivors if pred(f,world)==truth];total+=1
        key=f'{root}:policy:00000000';seen.add(key);rec=r[key];v=rec['value']
        ck(rec['kind']=='IdeaQuantifierProgramPolicy' and rec['links']=={'ACQUIRED_FROM_INQUIRY':root,'LAST_ACTIVATION_OBSERVATION':f'{root}:obs:{n-1:08}'},'policy links')
        ck(survivors==[family] and v['family']==family and v['through_events']==n and v['version']==0,'policy unsupported')
        ck(v['program']==next(x for x in q['candidate_definitions'] if x['family']==family) and v['program_sha256']==sha(v['program']),'activated program mismatch')
        ck(v['support']==support(measurements) and active(survivors,measurements,p) is None,'support or confirmation mismatch')
        ck(v['independent_acquisition_replay'] is True and all(v[k] is False for k in ('human_semantics_acquired','raw_english_mapping_acquired','world_commitment')),'unearned language/world commitment')
    ck(seen==set(r),'unexpected extra record keys')
    literals=set(strings(r));generated={s for s in literals if re.fullmatch(r'[0-9a-f]{64}|setworld-[0-9a-f]{32}|quantifier-program:a9h-opaque-[abcd](?::(?:obs|policy):[0-9]{8})?|sim-[0-9]{8}',s)}
    unknown=literals-REVIEWED-generated;ck(not unknown,'new text outside reviewed authored literal/ID allowlist')
    contact=[]
    for s in literals-generated:
        if ('@' in s or '://' in s or re.search(r'(?i)www\.|(?:\+?\d[\s\-().]*){10,}',s) or '/' in s or (len(s.encode())>100 and s!=SOURCE_ASSUMPTION)):contact.append(s)
    ck(not contact,'unreviewed contact/long text risk')
    report={'classification':'fresh public-only authored controlled A9h records; no human meaning/world truth or independent evaluation','base_prior_records_unchanged':2272,'base_prior_raw_payload_bytes_equal':True,'new_record_count':len(r),'new_kinds':d['added_record_kinds'],'exact_committed_physical_and_provenance_checks':True,'prior_provenance_edges':d['base']['provenance_edges'],'final_provenance_edges':d['final']['provenance_edges'],'independent_pool_worlds':len(p),'independently_replayed_active_observations':total,'independently_replayed_unique_policies':len(PROFILES),'reviewed_distinct_strings':len(literals),'exactly_allowlisted_generated_ids_or_hashes':len(generated),'new_unreviewed_risk_matches':0,'raw_corpora_or_private_graph_input':False,'public_logical_main_graph':d['final'],'record_diff_source_sha256':hashlib.sha256(a.diff.read_bytes()).hexdigest()}
    with a.out.open('x') as out:out.write(json.dumps(report,indent=2)+'\n')
    if a.exposure:
        h=lambda s:hashlib.sha256(s.encode()).hexdigest()
        # Text normalization is casefold + alphanumeric, as in cumulative
        # exposure ledger. Exact IDs conservatively include all reviewed strings.
        vals=set(literals)|{canon(v).decode() for v in r.values()}
        with a.exposure.open('x') as out:out.write(json.dumps({'classification':'authored public A9h-only reviewed strings, generated IDs and structured records; no external corpus','text_sha256':sorted({h(''.join(c for c in s.casefold() if c.isalnum())) for s in vals}),'id_sha256':sorted({h(s) for s in literals})},indent=2)+'\n')
    print(json.dumps(report,indent=2))
if __name__=='__main__':main()
