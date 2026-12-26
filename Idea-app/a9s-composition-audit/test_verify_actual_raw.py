import json,pathlib,tempfile,unittest,copy
import verify_actual_raw as v
P=pathlib.Path
BASE=P(__file__).parent
class Tests(unittest.TestCase):
 def fake_lattice(self):
  case=json.loads((BASE/'FIXTURES.json').read_bytes())['cases'][0];src=case['source_lattice'];cs=case['expected_classes'];ts=[];counts=[0]*6
  for st,cl in zip(src['tokens'],cs):
   ts.append({k:st[k] for k in ('start','end','text','kind','orthographic')}|{'classes':cl,'wrappers':[],'morphology_receipt_sha256':v.digest(st['morphology'])})
   vals=[len(st['readings']),len(cl),sum(len(c['admitted_member_ids']) for c in cl),sum(c['admitted'] for c in cl),0,0];counts=[a+b for a,b in zip(counts,vals)]
  l={'schema':'idea-a9s-class-lattice-v1','text_sha256':src['text_sha256'],'source_lattice_receipt_id':src['receipt_id'],'source_lattice_sha256':v.digest(src),'source_artifact_sha256':src['source_artifact_sha256'],'source_lattice':src,'source_replay':{'status':'verified_exact_lexical_lattice_receipt','receipt_id':src['receipt_id'],'text_sha256':src['text_sha256'],'source_artifact_sha256':src['source_artifact_sha256'],'exact_source_replay_verified':True,'complete_lattice':True,'world_commitment':False,'human_semantics_acquired':False},'tokens':ts,'classic_weights':False,'human_semantics_acquired':False,'world_commitment':False,'semantic_equivalence_claimed':False,'sense_resolved':False,'source_lattice_complete':True,'fixed_class_cap':8,'fixed_class_cap_satisfied':True,'status':'lexical_class_lattice_candidates'}
  l.update(dict(zip(('provenance_member_count','syntax_class_count','admitted_member_count','admitted_class_count','reusable_wrapper_count','weak_wrapper_count'),counts)));l['receipt_id']='a9s-lattice-'+v.digest(l)
  return case['raw'],l
 def test_exact_and_resealed_missing(self):
  q,l=self.fake_lattice();r=v.expected_partition(q,l);self.assertEqual(r['provenance_member_count'],15);self.assertEqual(r['syntax_class_count'],4)
  bad=copy.deepcopy(l);bad['tokens'][1]['classes'][0]['member_ids'].pop();bad['receipt_id']='a9s-lattice-'+v.digest({k:x for k,x in bad.items() if k!='receipt_id'})
  with self.assertRaises(ValueError):v.expected_partition(q,bad)
 def test_entire_eight_app_receipt_limit_mechanics(self):
  protocol=BASE.parent/'a9r-application-staging'/'AUTHORED-ACTUAL-PROBE-PROTOCOL.json';qs=v.read(protocol)['questions']
  def app(q,status):
   r={'schema':'idea-a9s-app-syntax-receipt-v1','status':status,'source_sha256':v.H(q.encode()),'syntax_candidate_admitted':False,**{k:False for k in v.FALSE}}
   if status=='abstain_application_receipt_limit':r.update({'receipt_byte_limit':3*1024*1024,'unsealed_receipt_bytes':4*1024*1024})
   r['receipt_sha256']=v.digest(r);return r
  with tempfile.TemporaryDirectory() as d:
   o=P(d);number=0
   def call(op,req,result,ok=True):
    nonlocal number;number+=1;p=o/f'{number:03}-{op}.json';p.write_bytes(v.C({'ok':ok,'result':result}));p.with_suffix('.request-sha256.txt').write_text(v.digest({'op':op,**req}));p.with_suffix('.transport.json').write_bytes(v.C({'exit':0,'elapsed_s':1.0}))
   call('a9s-compose-propose',{'text':qs[0]},app(qs[0],'abstain_no_registered_validated_fragment_index'))
   rows=[]
   for i,q in enumerate(qs):
    r=app(q,'abstain_application_receipt_limit');call('a9s-compose-propose',{'text':q},r)
    replay={'status':'verified_exact_current_compositional_receipt','receipt_sha256':r['receipt_sha256'],'proposal_status':r['status'],'syntax_candidate_admitted':False,**{k:False for k in v.FALSE if k!='classic_weights'}};call('a9s-compose-replay',{'text':q,'receipt':r},replay)
    if i==0:call('a9s-compose-replay',{'text':q,'receipt':r|{'receipt_sha256':'0'*64}},None,False)
    rows.append({'question':q,'A9r_prior_status':'abstain_resource_limit','status':r['status'],'admitted':False,'exact_replay':True})
   call('a9s-compose-propose',{'text':qs[0]},app(qs[0],'abstain_no_registered_validated_fragment_index'))
   summary={'exact_prior_protocol_sha256':v.BASE_SHA,'independent_human_test':False,'all_read_only_bytes_unchanged':True,'authored_queries':rows,'negative_cache_controls':['unregistered_graph']};(o/'SUMMARY.json').write_bytes(v.C(summary))
   result=v.check_directory(o,protocol);self.assertEqual(result['whole_authored_denominator'],8);self.assertEqual(result['partition_available_count'],0);self.assertEqual(result['actual_admitted_count'],0)
   next(o.glob('*-a9s-compose-replay.json')).unlink()
   with self.assertRaises(ValueError):v.check_directory(o,protocol)
if __name__=='__main__':unittest.main()
