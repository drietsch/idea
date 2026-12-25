"""Fake emitted candidate receipts, not an actual model run or corpus access."""
import copy, unittest
from repliqa_gate import screen, exact_spans
from test_authored_gate import fixture, DOC
from typed_gate import *
def result_fixture(inp):
    b=inp['context'].encode();source='a9-reader-'+h(b);snapshot=h('authored-fake-snapshot')
    def s(text):
        a,e=exact_spans(inp['context'],text)[0]
        return {'source':source,'start_byte':a,'end_byte':e,'text':text}
    def raw(sp):return {k:sp[k] for k in ('start_byte','end_byte','text')}
    agent='discourse:'+source+':entity:0';theme='discourse:'+source+':entity:1'
    query={'clauses':[{'predicate':'place','agent':{'entity':agent},'theme':{'var':'answer'}}],'select':['answer']}
    whole=s('Véruq placed a tin compass beside the orchid.')
    pred=s('placed'); ag=s('Véruq'); obj=s('a tin compass')
    roles={'agent':{'entity':agent,'mention':ag,'grounds':[ag]},'theme':{'entity':theme,'mention':obj,'grounds':[obj]}}
    w={'clause':0,'claim_id':'discourse:'+source+':claim:0','predicate':'place','whole_evidence':whole,
       'predicate_evidence':pred,'roles':roles,'commitment':'passage_claim_only','polarity':'positive','scope_depth':0,'world_commitment':False}
    jr={'query_kind':'typed_positive_conjunctive_deduction_not_raw_english','status':'supported_by_passage','world_commitment':False,
        'answers':[{'selected':{'answer':theme},'bindings':{'answer':theme},'evidence':[w]}]}
    orig={'entity':theme,'answer_spans':[raw(obj)],'witnesses':[{'claim_id':w['claim_id'],'predicate':'place','whole':raw(whole),
          'predicate_span':raw(pred),'roles':{rr:{'entity':v['entity'],'mention':raw(v['mention']),'grounds':[raw(x) for x in v['grounds']]} for rr,v in roles.items()}}]}
    proof={'source_snapshot_sha256':snapshot,'query_sha256':canon(query),'result_sha256':canon(jr),'verified_positive_witnesses':1,
           'verification':'positive proof soundness against exact cold document graph only','completeness_verified':False,
           'world_truth_verified':False,'abstention_verified_as_correct':False}
    return {'schema':SCHEMA,'status':POSITIVE,'source_sha256':h(b),'question_sha256':h(inp['question']),
            'source_id':source,'source_snapshot_sha256':snapshot,'world_commitment':False,'asserted_world_fact':False,
            'raw_text_persisted':False,'complete_answer_verified':False,'unknown_means_no_proved_answer_not_false':True,
            'conditional_alternatives':[],'verified_answers':[orig],
            'admitted_fragments':[{'original_span':raw(whole),'joined_start_byte':0,'joined_end_byte':whole['end_byte']}],
            'question_compiler':{'status':'typed_query_candidate','world_commitment':False,'query':query,'wh_role':'theme'},
            'executions':[{'typed_query':query,'joined_coordinate_execution':jr,'proof_verification':proof,
                           'class_constraint_verification':None,'original_coordinate_answers':[orig]}]}
def abstain(inp,conditional=False):
    return {'schema':SCHEMA,'status':'reference_confirmation_required' if conditional else 'unsupported_passage',
            'source_sha256':h(inp['context']),'question_sha256':h(inp['question']),
            'world_commitment':False,'asserted_world_fact':False,'raw_text_persisted':False,
            'complete_answer_verified':False,'unknown_means_no_proved_answer_not_false':True,
            'verified_answers':[],'conditional_alternatives':[{'identity_confirmed':False,'conditional_not_answer':True}] if conditional else []}
class TypedGateTest(unittest.TestCase):
    def setUp(self):
        i,g,_,_=screen(fixture(),set(),set());self.inputs={r['id']:r for r in i};self.gold={r['id']:r for r in g}
        self.inp=i[0];self.pos=result_fixture(self.inp)
    def test_exact_receipt_utf8(self):
        status,answers=classify(self.pos,self.inp)
        self.assertEqual(status,POSITIVE);self.assertEqual(surfaces(answers),['a tin compass'])
        self.assertEqual(answers[0]['answer_spans'][0]['text'],'a tin compass')
    def test_tampering(self):
        for mut in [
            lambda p:p.update(source_sha256='0'*64),
            lambda p:p.update(complete_answer_verified=True),
            lambda p:p['verified_answers'][0]['answer_spans'][0].update(start_byte=2),
            lambda p:p['executions'][0]['proof_verification'].update(verified_positive_witnesses=0),
            lambda p:p['executions'][0]['proof_verification'].update(result_sha256='0'*64),
            lambda p:p['executions'][0]['proof_verification'].update(world_truth_verified=True),
            lambda p:p['executions'][0]['original_coordinate_answers'][0]['witnesses'][0]['whole'].update(text='altered'),
            lambda p:p['admitted_fragments'][0].update(joined_start_byte=1),
            lambda p:p.update(conditional_alternatives=[{'identity_confirmed':False,'conditional_not_answer':True}]),
            lambda p:p['question_compiler'].update(wh_role='agent')
        ]:
            p=copy.deepcopy(self.pos);mut(p)
            with self.assertRaises((ValueError,TypeError,KeyError)):classify(p,self.inp)
    def test_class_receipt_binds_query(self):
        v=copy.deepcopy(self.pos);comp=v['question_compiler'];e=v['executions'][0];q=comp.pop('query')
        cc={'entity':q['clauses'][0]['agent']['entity'],'class':'person'}
        comp.update(status='typed_class_query_candidates',query_candidates=[{'query':q,'class_candidate':cc}],
                    class_grounding={'role':'agent','class':'person','inventory_closed':False})
        e['class_constraint_verification']={'class_constraint_verified':True,'world_truth_verified':False,'inventory_closed':False,
            'query_sha256':canon(q),'source_snapshot_sha256':v['source_snapshot_sha256'],'candidate_sha256':canon(cc),
            'entity':cc['entity'],'class':'person','role':'agent'}
        self.assertEqual(classify(v,self.inp)[0],POSITIVE)
        e['class_constraint_verification']['class']='animal'
        with self.assertRaises(ValueError):classify(v,self.inp)
    def test_conditionals_never_answer(self):
        p=abstain(self.inp,True);p['conditional_alternatives'][0]['executions']=self.pos['executions']
        self.assertEqual(classify(p,self.inp),('reference_confirmation_required',[]))
        p['verified_answers']=self.pos['verified_answers']
        with self.assertRaises(ValueError):classify(p,self.inp)
    def test_shard_merge_records_errors_and_rejects_missing(self):
        import tempfile
        groups=[];inputs={}
        for d in range(SAMPLE_SIZE):
            ids=[f'fake-shard-{d}-{j}' for j in range(5)]
            groups.append({'group_id':f'fake-shard-group-{d}','row_ids':ids})
            inputs.update({i:{'id':i,'context':DOC,'question':self.inp['question'],'answers':[]} for i in ids})
        with tempfile.TemporaryDirectory() as td:
            root=P(td);freeze=root/'freeze';freeze.write_text('authored-fake-freeze')
            screen={'input_sha256':canon(inputs),'groups_sha256':canon(groups)}
            paths=[]
            for st in range(0,SAMPLE_SIZE,SHARD_GROUPS):
                out=root/f'shard-{st}.jsonl'
                with out.open('w') as f:
                    for g in groups[st:st+SHARD_GROUPS]:
                        for i in g['row_ids']:f.write(json.dumps({'id':i,'ok':False,'error_kind':'authored-fake-error'})+'\n')
                receipt_write(str(out)+'.receipt.json',shard_meta(inputs,groups,screen,freeze,st,SHARD_GROUPS,out))
                paths.append(out)
            with self.assertRaises(ValueError):merge_shards(inputs,groups,screen,freeze,paths[:-1],root/'missing')
            with self.assertRaises(ValueError):merge_shards(inputs,groups,screen,freeze,paths+[paths[0]],root/'duplicate')
            out=root/'merged';merge_shards(inputs,groups,screen,freeze,list(reversed(paths)),out)
            result=rows_read(out);self.assertEqual(list(result),list(inputs));self.assertTrue(all(not v['ok'] for v in result.values()))
            with self.assertRaises(ValueError):range_plan(1,24)
    def test_separate_denominator_and_missing(self):
        preds={i:{'id':i,'ok':True,'result':abstain(x)} for i,x in self.inputs.items()}
        preds[self.inp['id']]={'ok':True,'result':self.pos}
        out=score_typed(self.inputs,self.gold,preds)
        self.assertEqual(out['counts']['answerable_strict_render_EM'],1)
        self.assertEqual(out['metrics']['unanswerable_abstention_rate'],1)
        self.assertEqual(out['metrics']['answerable_positive_witness_coverage'],1/3)
        self.assertEqual(out['metrics']['evidence_all_witnesses_contained_recall'],1/3)
        un=next(i for i,g in self.gold.items() if not g['answerable'])
        preds[un]={'ok':True,'result':result_fixture(self.inputs[un])}
        other=next(i for i in preds if i not in (self.inp['id'],un));preds.pop(other)
        out=score_typed(self.inputs,self.gold,preds)
        self.assertEqual(out['counts']['unsafe_unanswerable_positive_rows'],1)
        self.assertEqual(out['counts']['missing'],1)
if __name__=='__main__':unittest.main()
