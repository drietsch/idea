"""Authored checker tests plus explicitly exposed archived C7 evidence.
No candidate invocation, Store, registry, or graph access.
"""
import unittest,json,copy
from pathlib import Path
from descriptor_audit import *
from semantic_audit import *
from fixture_audit import FixtureOracle,load,PRIOR
from actual_audit import CHOOSE,SELECT,VERIFY,REFUSE,TRANSPORT

def c7():return load(ROOT/'graph-tools/a10-root/C7-CLARIFICATION-PRIOR.json')
def authored_selected(current,d):
    """Build a synthetic checker wire fixture, never a native actual receipt."""
    ds,conditional=derive_choices(current);want=expected_partition(current,d);req=current['request'];sel=copy.deepcopy(req);sel['scope']['extent']=physical_extent(d['scope'])
    dv={'schema':'idea-a10b-current-selected-descriptor-v1','selected_descriptor':d,'descriptors':ds,'conditional_point_roots':conditional,'selected_extent':sel['scope']['extent'],'original_request_sha256':digest(req),'current_authority_receipt_sha256':current['receipt_sha256'],'generation_sha256':current['generation_sha256']}
    rp=[]
    for j,x in enumerate(current['probes']):
        k=x['root_key'];a0=x['probe']['authority']
        if k.startswith('a9z-interval:'):
            p=want['partition'][0];a={'kind':'a10b_selected_interval_authority','original_probe_index':j,'original_authority_sha256':digest(a0),'selected_binding_index':p['selected_binding_index'],'selected_grounding_sha256':digest(p['selected_grounding']),'selected_row_indices':p['selected_row_indices'],'disjoint_row_indices':p['disjoint_row_indices'],'full_raw_rows_retained_in_current_authority':True,'selected_physical_evaluation_replayed':True}
            probe={'disposition':'candidate','reason':'current_user_selected_interval_models','scope':d['scope'],'rows':p['selected_rows'],'authority':a,'work':{'historical_records':0,'truth_evaluations':0,'manifest_projections':0}}
        else:
            q=fresh_point_probe(x,sel['scope']['extent']);new=q['authority'];same=sorted(k for k,v in new.items()if a0.get(k)==v and k in a0);changed={k:v for k,v in new.items()if k not in same}
            probe={**q,'authority':{'kind':'a10b_fresh_verified_exclusion','original_probe_index':j,'original_authority_sha256':digest(a0),'unchanged_authority_keys':same,'changed_authority_fields':changed,'fresh_authority_sha256':digest(new)}}
        rp.append({'root_key':k,'probe':probe})
    inv=copy.deepcopy(current['inventory']);w=copy.deepcopy(current['base_work']);w['truth_evaluations']+=sum(x['completion']['unknown']+1 for p in want['partition']for x in p['selected_grounding']['evaluation']['interpretation_evaluations'])
    diag={'trusted_scope_partition':True,'current_authority_receipt_sha256':current['receipt_sha256'],'descriptor_validation_sha256':digest(dv),'partition_sha256':digest(want['partition']),'legacy_ask_invoked':False,'one_shared_generation_meter':True,'no_final_answer_cache':True}
    full={'schema':'idea-a10-unified-question-receipt-v1','generation_sha256':current['generation_sha256'],'request':sel,'inventory':inv,'root_keys':current['root_keys'],'probes':rp,'base_work':w,'diagnostic':diag,'root_count':len(rp),'integrity_errors':[],'request_error':None,'compact_refusal':False,'human_semantics_acquired':False,'gold_syntax_supplied':False,'world_commitment':False}
    full.update(reduction(full));full['receipt_sha256']=digest(full);summary={k:v for k,v in full.items()if k not in ('inventory','root_keys','probes','request')}
    gap=prompt=None
    if want['answer'] is None:
        gs=[p['selected_grounding']for p in want['partition']];gap=need_observation(want['scene'],d['scope'],gs);gap['scope_pins']=sorted({g['scope']['scope_pin']for g in gs});prompt=observation_presentation(want['scene'],gap,d['class_alias'],d['place_alias'])
    r=dict(schema='idea-a10b-scoped-selection-receipt-v1',status=want['status'],answer=want['answer'],generation_sha256=current['generation_sha256'],request=req,selected_request=sel,current_authority=current,descriptor_validation=dv,partition=want['partition'],scoped_probes=rp,scoped_reduction=summary,work=full['work'],raw_row_count=8,selected_row_count=4,disjoint_row_count=4,observation_request=gap,presentation=prompt,compact_refusal=False,human_semantics_acquired=False,gold_syntax_supplied=False,world_commitment=False,writes=0,learning=False)
    r['receipt_sha256']=digest(r);return r

class AuditTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.current=c7();pin=load(PRIOR/'ambiguous-scope/BOOK-PIN.json');cls.book=QueryAudit(load(PRIOR/pin['file']))
        assert cls.book.query(cls.current)['verified']
    def test_exact_prior_scope_and_partition(self):
        ds,cond=derive_choices(self.current)
        self.assertEqual(len(cond),4);self.assertEqual([d['byte_span']for d in ds],[[59,65],[59,65]])
        self.assertEqual(presentation(ds)['labels'],['window (ticks 0 < t ≤ 10)','window (ticks 10 < t ≤ 20)','Neither / not sure'])
        for d,ans in zip(ds,[None,True]):
            p=expected_partition(self.current,d);self.assertEqual((len(p['selected_rows']),len(p['disjoint']),p['answer']),(4,4,ans))
    def test_neutral_truth_independent_and_extra_alias_refusal(self):
        ds,_=derive_choices(self.current);r=copy.deepcopy(self.current)
        for row in r['probes'][-1]['probe']['rows']:row['answer']=False
        self.assertEqual(derive_choices(r)[0],ds)
        r['probes'][-1]['probe']['authority']['binding_inventory']['hits'].append(copy.deepcopy(r['probes'][-1]['probe']['authority']['binding_inventory']['hits'][0]))
        self.assertIsNone(choices_or_none(r))
    def test_synthetic_exact_selected_wire_and_nonvacuous_tampers(self):
        for d in derive_choices(self.current)[0]:
            r=authored_selected(self.current,d);self.assertEqual(verify_selected(r,self.book)['selected_rows'],4)
        d=derive_choices(self.current)[0][1];r=authored_selected(self.current,d)
        for mutate in (lambda x:x['partition'][0]['disjoint_row_indices'].pop(),lambda x:x['partition'][0]['selected_grounding']['scope']['objects'][0]['witnesses'][0].update(id='changed'),lambda x:x['scoped_probes'][0]['probe']['authority'].update(fresh_authority_sha256='0'*64),lambda x:x['descriptor_validation']['descriptors'].pop(),lambda x:x['scoped_reduction']['base_work'].update(truth_evaluations=x['current_authority']['base_work']['truth_evaluations'])):
            y=copy.deepcopy(r);mutate(y);y['receipt_sha256']=digest({k:v for k,v in y.items()if k!='receipt_sha256'})
            with self.assertRaises(InvalidEvidence):verify_selected(y,self.book)
    def test_fixed_denominator(self):
        fixed=set(CHOOSE)|set(SELECT)|set(VERIFY)|set(REFUSE)|set(TRANSPORT)|{1,8,9,28,51,52}|set(range(32,36))|set(range(39,43))
        self.assertEqual(fixed,set(range(1,55)))
if __name__=='__main__':unittest.main()
