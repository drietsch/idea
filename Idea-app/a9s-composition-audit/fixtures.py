#!/usr/bin/env python3
"""A9s independent artificial quotient and syntax fixture manifest, no candidate imports."""
import argparse,copy,hashlib,importlib.util,json,pathlib
from collections import defaultdict
ROOT=pathlib.Path(__file__).resolve().parents[1]
OLD=ROOT/'a9r-composition-audit'/'FIXTURES.json'
OLD_SHA='0ab9932fbc8666fca41e1464efd22ae9c27a7355fddea15deab0841085920087'
RAW=ROOT/'a9r-application-staging'/'AUTHORED-ACTUAL-PROBE-PROTOCOL.json'
RAW_SHA='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389'
ORACLE=ROOT/'a9r-composition-audit'/'oracle.py'
ORACLE_SHA='4c0d80a7082bdc8f39276b06808c93f098fdff8611a6323b10caa1aea1afb877'

def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def sha(b):return hashlib.sha256(b).hexdigest()
def raw(s):return sha(s.encode())
def seal(value,field,prefix):return prefix+sha(canonical({k:v for k,v in value.items() if k!=field}))
def seal_member(r):r['id']=seal(r,'id','a9r-read-');return r

def member(t,r,i=0):
 return seal_member({'start':t['start_byte'],'end':t['end_byte'],'surface':t['surface'],'lemma':r['lemma'],'lemma_sha256':raw(r['lemma']),'upos':r['shape']['upos'],'xpos':r['shape']['xpos'],'feats':copy.deepcopy(r['shape']['feats']),'provenance':'invented_authored_fixture_only','admitted':r['admitted'],'source_attested_exact_form':False,'evidence':{'invented_member':i,'human_source':False}})

def source(c):
 ts=[]
 for t in c['tokens']:
  ts.append({'start':t['start_byte'],'end':t['end_byte'],'text':t['surface'],'kind':'punctuation' if t['surface']=='.' else 'word','orthographic':True,'readings':[member(t,r,i) for i,r in enumerate(t['readings'])],'wrappers':[],'morphology':None})
 out={'schema':'idea-a9r-raw-lexical-lattice-v1','status':'lexical_lattice_candidates','text_sha256':raw(c['raw']),'source_artifact_sha256':raw('invented synthetic A9s fixture, not EWT'),'tokens':ts,'diagnostics':[],'classic_weights':False,'human_semantics_acquired':False,'world_commitment':False}
 return reseal(out)

def reseal(out):out['receipt_id']=seal(out,'receipt_id','a9r-lattice-');return out

def clone_member(r,i,**changes):
 q=copy.deepcopy(r);q['evidence']['invented_member']=i;q.update(changes)
 q['lemma_sha256']=raw(q['lemma']);return seal_member(q)

def key(r):return {k:r[k] for k in ('start','end','surface','lemma','lemma_sha256','upos','xpos','feats')}

def quotient(lattice):
 # Independent simple partition relation. No A9s runtime, no old output.
 all_seen=set();out=[]
 for t in lattice['tokens']:
  buckets=defaultdict(list)
  for r in t['readings']:
   assert r['id']==seal(r,'id','a9r-read-') and r['id'] not in all_seen
   assert r['start']==t['start'] and r['end']==t['end'] and r['surface']==t['text'] and r['lemma_sha256']==raw(r['lemma'])
   all_seen.add(r['id']);buckets[canonical(key(r))].append(r)
  classes=[]
  for k,rs in buckets.items():
   members=sorted(r['id'] for r in rs);admitted=sorted(r['id'] for r in rs if r['admitted'])
   classes.append(json.loads(k)|{'class_id':'a9s-class-'+sha(k),'member_ids':members,'admitted_member_ids':admitted,'admitted':bool(admitted)})
  out.append(sorted(classes,key=lambda x:x['class_id']))
 return out

def get_old():
 assert sha(OLD.read_bytes())==OLD_SHA and sha(RAW.read_bytes())==RAW_SHA and sha(ORACLE.read_bytes())==ORACLE_SHA
 return {c['id']:c for c in json.loads(OLD.read_bytes())['cases']}

def tree_oracle(raw_text,bank,source_lattice,classes):
 spec=importlib.util.spec_from_file_location('r4_independent_tree_oracle',ORACLE);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
 ts=[]
 for t,cs in zip(source_lattice['tokens'],classes):
  ts.append({'surface':t['text'],'start_byte':t['start'],'end_byte':t['end'],'readings':[{'id':c['class_id'],'lemma':c['lemma'],'shape':{k:c[k] for k in ('upos','xpos','feats')},'admitted':c['admitted']} for c in cs]})
 out=m.predict({'raw':raw_text,'tokens':ts,'catalogue':bank});return [{**{k:v for k,v in t.items() if k!='readings'},'class_ids':t['readings']} for t in out['trees']]

def make(cid,base,mutator,status,*,control=None,n_trees=None):
 l=source(base);mutator(l);reseal(l);cs=quotient(l)
 trees=tree_oracle(base['raw'],base['catalogue'],l,cs)
 if n_trees is not None:assert len(trees)==n_trees,(cid,len(trees))
 if status=='unique_admitted':assert len(trees)==1 and trees[0]['admitted'],cid
 if status=='unique_unadmitted':assert len(trees)==1 and not trees[0]['admitted'],cid
 if status=='ambiguous':assert len(trees)>1,cid
 if status=='no_tree':assert not trees,cid
 return {'id':cid,'raw':base['raw'],'source_lattice':l,'catalogue':base['catalogue'],'expected_class_counts':[len(x) for x in cs],'expected_classes':cs,'expected_all_mathematical_trees':trees,'expected_status':status,'control':control}

def build():
 x=get_old();simple=x['R4-01-overlap-complete'];two=x['R4-04-two-complete-trees'];slot=x['R4-19-unseen-exact-typed-slot'];nonreuse=x['R4-05-nonreusable-competitor']
 def no(l):pass
 def equiv(l):
  t=l['tokens'][1];r=t['readings'][0];t['readings']=[clone_member(r,i,admitted=i in (0,7)) for i in range(12)]
 def weak(l):
  t=l['tokens'][1];r=t['readings'][0];t['readings']=[clone_member(r,i,admitted=False) for i in range(5)]
 def distinct(l,n):
  t=l['tokens'][1];r=t['readings'][0];t['readings']=[r]+[clone_member(r,i,lemma='noncelemma'+str(i),admitted=False) for i in range(1,n)]
 def incompatible_feature(l):
  t=l['tokens'][2];r=t['readings'][0];t['readings'].append(clone_member(r,1,feats={'Number':'Plur'},admitted=False))
 def weak_slot(l):
  t=l['tokens'][2];r=t['readings'][0];t['readings'].append(clone_member(r,1,lemma='velnux',admitted=False))
 def wrapper(l,reusable):
  t=l['tokens'][1];w={'start':t['start'],'end':t['end'],'surface':t['text'],'reusable':reusable,'admitted':False,'exact_component_alignment':False,'evidence':{'invented_wrapper_only':True,'human_source':False}}
  w['id']=seal(w,'id','a9r-wrapper-');t['wrappers']=[w]
 def strong_slot(l):
  t=l['tokens'][2];r=t['readings'][0];t['readings'].append(clone_member(r,1,lemma='velnux',admitted=True))
 cases=[make('S01-twelve-equivalent-two-admitted',simple,equiv,'unique_admitted',n_trees=1),
        make('S02-equivalent-weak-only',simple,weak,'unique_unadmitted',n_trees=1),
        make('S03-different-feature-not-merged',simple,incompatible_feature,'unique_admitted',n_trees=1),
        make('S04-weak-typed-slot-competitor',slot,weak_slot,'ambiguous',n_trees=2),
        make('S05-admitted-typed-slot-competitor',slot,strong_slot,'ambiguous',n_trees=2),
        make('S06-nine-distinct-cap',simple,lambda l:distinct(l,9),'resource_class_cap',n_trees=1),
        make('S07-eight-distinct-complete',simple,lambda l:distinct(l,8),'unique_admitted',n_trees=1),
        make('S08-two-topologies-after-quotient',two,equiv,'ambiguous',n_trees=2),
        make('S09-nonreusable-topology-rival',nonreuse,equiv,'ambiguous',n_trees=2),
        make('S10-cap-one-two-topologies',two,equiv,'resource_candidate_cap',control='max_candidates=1',n_trees=2),
        make('S11-state-budget-before-exhaustion',simple,equiv,'resource_state_cap',control='max_states=1',n_trees=1),
        make('S12-omitted-provenance-after-reseal',simple,equiv,'tamper_rejected',control='drop_one_weak_member_and_reseal_class_lattice',n_trees=1),
        make('S13-forged-admitted-members-after-reseal',simple,equiv,'tamper_rejected',control='promote_weak_member_to_admitted_and_reseal_class_lattice',n_trees=1),
        make('S14-illegal-feature-merge-after-reseal',simple,incompatible_feature,'tamper_rejected',control='merge_two_distinct_feature_classes_and_reseal_class_lattice',n_trees=1),
        make('S15-source-evidence-tamper-after-reseal',simple,equiv,'tamper_rejected',control='change_source_member_evidence_without_resealing_member_then_reseal_outer',n_trees=1),
        make('S16-false-uniqueness-after-reseal',two,equiv,'tamper_rejected',control='remove_competing_complete_tree_and_claim_unique',n_trees=2),
        make('S18-weak-wrapper-preserved',simple,lambda l:wrapper(l,False),'weak_wrapper_block',n_trees=1),
        make('S19-reusable-wrapper-preserved',simple,lambda l:wrapper(l,True),'reusable_wrapper_block',n_trees=1),
        make('S20-proof-reference-budget-no-member-pruning',simple,equiv,'resource_proof_cap',control='max_proof_edges=10',n_trees=1)]
 assert cases[0]['expected_class_counts']==[1,1,1,1]
 assert cases[5]['expected_class_counts']==[1,9,1,1]
 assert cases[6]['expected_class_counts']==[1,8,1,1]
 # Standalone identical reading key with different spans must remain separate.
 case=copy.deepcopy(cases[0]);case['id']='S17-identical-lemma-shape-different-spans';case['catalogue']=[];case['expected_all_mathematical_trees']=[];case['expected_status']='no_tree';case['control']='quotient_only_two_exact_spans'
 rawtxt='velnum velnum';rs=[]
 for start in (0,7):
  t={'start_byte':start,'end_byte':start+6,'surface':'velnum'};r={'lemma':'velnum','shape':{'upos':'NOUN','xpos':'NN','feats':{'Number':'Sing'}},'admitted':True}
  rs.append({'start':start,'end':start+6,'text':'velnum','kind':'word','orthographic':True,'readings':[member(t,r,0)],'wrappers':[],'morphology':None})
 case['raw']=rawtxt;case['source_lattice']['tokens']=rs;case['source_lattice']['text_sha256']=raw(rawtxt);reseal(case['source_lattice']);case['expected_classes']=quotient(case['source_lattice']);case['expected_class_counts']=[1,1]
 assert case['expected_classes'][0][0]['class_id']!=case['expected_classes'][1][0]['class_id'];cases.append(case)
 cases.sort(key=lambda c:c['id'])
 return cases

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=pathlib.Path,required=True);a=p.parse_args();rows=build()
 with a.output.open('xb') as f:f.write(canonical({'schema':'idea-a9s-authored-differential-fixtures-v1','old_typed_fixture_sha256':OLD_SHA,'old_raw_protocol_sha256':RAW_SHA,'independent_tree_oracle_sha256':ORACLE_SHA,'cases':rows})+b'\n')
 print(json.dumps({'fixtures':len(rows),'expected_independent_partition_and_tree_oracles_checked':len(rows),'sha256':sha(a.output.read_bytes())}))
if __name__=='__main__':main()
