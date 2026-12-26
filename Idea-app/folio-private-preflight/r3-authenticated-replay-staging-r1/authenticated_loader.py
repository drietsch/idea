"""Reconstructed prospective R1 after reset, not former frozen bytes.
Freeze hashes opaque inputs + metadata; execute only separately approved SHA.
Reconstruct exact private R2/R3 bytes from existing TRAIN; do not decode stored
private rule/pair files; emit aggregate counts only. No raw egress, no network.
"""
import argparse,hashlib,os,sys
from pathlib import Path
from collections import Counter
import custody_replay as cr
import independent_inventory as ii
HERE=Path(__file__).resolve().parent;ROOT=HERE.parents[2];BASE=ROOT/'graph-tools/a10b-root'
GUARD=HERE.parent/'independent-validation-preflight-r1/guarded_projection.py';R2=BASE/'folio-train-private-r2';R3=BASE/'folio-train-private-r3'
RAW=BASE/'folio-train-private/folio-train.jsonl';VAL=BASE/'folio-v0-private-r1/custody/PRIVATE-POSTCAMPAIGN-EXPOSURE.json';LICENSE=BASE/'folio-metadata/LICENSE.txt'
R3P={'FREEZE-R3.json':'86f467ed217f76503bd8443cce5af71ad919f1aa0bb6ef7dc8a260406ce1f2d9','learning/R3-SEALED.json':'63f8f5a8d1a5781c6dea75e93f53794c5c871adcf8ffc3689befc51c96699f26','learning/SUMMARY.json':'67b9a712d04a07dc3abf5dbd87f177af9771fc11c56b89b6d9705fcebbf2e869','learning/PRIVATE-RULE-INVENTORY.json':'c35add5b9cf78a7c54cd8f936173d221911b7a695b5dfdd5b271f9ef18b3661f'}
R2P={'FREEZE-R2.json':'bd91666c1814b17d6b0b728ce24e9f00e0b6271bad21a50bb514922ae6c45629','custody/CUSTODY-SEALED.json':'a7d36c82ddd19273a01f2f90a3a2b7e0f0bccbcbaae91911acc558fbe3afc552','custody/QUALIFICATION.json':'6a026b6a17a0be098ea91d31d2648b5651cd3a06efd27a068c582722a92d4eb1','learning/SUMMARY.json':'83933ca1f3e9c803235cd99aa1a83e6ee5db8371eba976409102021494511879','learning/PRIVATE-RULE-INVENTORY.json':'2ff10c97309f459bb73ba74e8c338c34ab201766eace785a2c6681f680aa8a2c'}
PINS={'raw_sha256':'008d34b750d31fa7f014e953228adf4db81ec34bbda9e7f67c96c60438d1e6b2','raw_bytes':787496,'train_git_blob':'6b199ee52af24a6e74fda22f87760a8647c9dbbd','validation_delta_sha256':'0f0eab7ca5063a0e95d59dca4bf75fd8bf9440cf271dd0e14b4f8ba92198822d','license_sha256':'da89f9867822be4b8adb1e601d9e9226c195016c6508015eb7593e68ead0c98a'}
COUNTS={'confirmed_reusable':18,'blocked_applicable_counterevidence':1,'conflict':4,'insufficient_support':272}
SAFE_FAILURES=set('metadata_chain fixed_actual_census source_status_contract source_rights_scope custody_chain freeze_sha freeze_changed private_output_path validation_hash_scope independent_custody_bytes independent_pair_bytes independent_qualification_bytes independent_exposure_bytes independent_r3_inventory_bytes independent_r3_aggregate guard_runtime_rejected_inventory guard_full_inventory_replay guard_train_formula_mismatch exact_no_write guard_world_claim guard_unsupported_status raw_stream_pin opaque_file_pin canonical_metadata expected_source_caps guard_source_changed unsafe_file_path actual_requires_frozen_authorization'.split())
def need(v,m):
    if not v:raise cr.Refuse(m)
def safe_path(root,rel):
    rel=Path(rel);need(not rel.is_absolute()and rel.parts and '..'not in rel.parts,'unsafe_file_path');current=root
    for part in rel.parts:
        current=current/part;need(not current.is_symlink(),'unsafe_file_path')
    need(current.is_file(),'unsafe_file_path');return current
def sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def meta(p):
    b=p.read_bytes();x=cr.strict(b);need(cr.canon(x)==b,'canonical_metadata');return x
def exact(root,m):
    for rel,h in m.items():need(sha(safe_path(root,rel))==h,'opaque_file_pin')
def stream_git(p):
    l=p.stat().st_size;h=hashlib.sha1(b'blob '+str(l).encode()+b'\x00')
    with p.open('rb')as f:
        while b:=f.read(1<<20):h.update(b)
    return h.hexdigest()
def source_files():
    files=sorted(p for p in HERE.iterdir()if p.is_file()and p.suffix in('.py','.md'))+[GUARD]
    return {p.relative_to(ROOT).as_posix():sha(p)for p in files}
def historical():
    exact(R2,R2P);exact(R3,R3P)
    f2=meta(R2/'FREEZE-R2.json');f3=meta(R3/'FREEZE-R3.json');s2=meta(R2/'custody/CUSTODY-SEALED.json');s3=meta(R3/'learning/R3-SEALED.json');q=meta(R2/'custody/QUALIFICATION.json');r=meta(R3/'learning/SUMMARY.json')
    need(f2['schema']=='folio-v0-private-training-blank-carrier-r2-v1'and f3['schema']=='folio-v0-private-training-cardinality-remediation-v1'and s2['schema']=='folio-v0-private-training-custody-v1'and s3['schema']=='folio-v0-private-training-cardinality-seal-v1','metadata_chain')
    need(f3['r2_pins']==s3['r2_pins']==R2P and s2['freeze_sha256']==R2P['FREEZE-R2.json'] and s3['r3_freeze_sha256']==R3P['FREEZE-R3.json'] and s3['summary_sha256']==R3P['learning/SUMMARY.json'] and r['freeze_sha256']==R2P['FREEZE-R2.json']and r['custody_seal_sha256']==R2P['custody/CUSTODY-SEALED.json'],'metadata_chain')
    need(s3['inventory_sha256']==r['inventory_sha256']==R3P['learning/PRIVATE-RULE-INVENTORY.json']and f3['pairs_sha256']==s3['pairs_sha256']==s2['annotation_pairs_sha256'] and s3['applied_bounds']==f3['bounds'],'custody_chain')
    need(s2['train_blob_sha256']==f2['train_blob_sha256']==PINS['raw_sha256'] and s2['train_git_blob']==f2['train_git_blob']==PINS['train_git_blob']and s2['validation_delta_sha256']==f2['validation_delta_sha256']==PINS['validation_delta_sha256'],'custody_chain')
    dirs=[(BASE/'folio-train-private',f2['first_campaign_pins']),(BASE/'folio-train-private-r1',f2['r1_pins'])]
    for root,m in dirs:exact(root,m)
    for m in (f2['source'],f2['r1_source'],f2['r2_source'],f3['source']):exact(ROOT,m)
    cust={'custody/ANNOTATION-PAIRS.json':s2['annotation_pairs_sha256'],'custody/TRAIN-CUSTODY.json':s2['custody_sha256'],'custody/QUALIFICATION.json':s2['qualification_sha256'],'custody/PRIVATE-TRAIN-EXPOSURE.json':s2['exposure_sha256']};exact(R2,cust)
    need(all(safe_path(ROOT,p.relative_to(ROOT))==p for p in (RAW,VAL,LICENSE)),'unsafe_file_path')
    need(RAW.stat().st_size==PINS['raw_bytes']and sha(RAW)==PINS['raw_sha256']and stream_git(RAW)==PINS['train_git_blob']and sha(VAL)==PINS['validation_delta_sha256']and sha(LICENSE)==PINS['license_sha256'],'raw_stream_pin')
    need(r['qualification']==q and q['raw_rows']==1004 and q['qualified_rows']==978 and q['qualified_groups']==322 and s2['pair_count']==f3['pair_count']==q['annotation_pairs']==1604 and r['annotation_pairs']==1604 and r['aligned']==371 and r['rule_counts']==COUNTS and r['confirmed_reusable']==18 and sum(r['alignment_rejection_counts'].values())==1233 and r['independent_train_replay_complete'] is True,'fixed_actual_census')
    need(q['labels_forwarded']is q['label_values_used']is q['validation_teacher_used']is False and q['premises_only_teacher'] is True and q['conclusions_used_as_teacher']==0 and q['conclusion_gold_available'] is False and r['world_commitment'] is r['human_accuracy_claim'] is r['independent_human_evaluation'] is r['canonical_rust_integrated'] is r['private_data_released'] is False and s3['private_only']is True and s3['training_only']is True,'source_status_contract')
    rights=f2['rights'];need(rights['full_official_v0_private_qualified'] and rights['private_training_only']and rights['validation_reserved_never_training']and rights['train_only']and rights['license']=='CC-BY-SA-4.0','source_rights_scope')
    expected_bounds={'max_alignment_occurrences':256,'max_alternative_ast_per_frame':1604,'max_match_states_per_frame':4096,'max_receipts':8192,'max_replay_checks':2000000,'max_rules':1604,'max_symbols':8,'max_tokens':32}
    need(f3['bounds']==expected_bounds and f3['previous_rule_cap']==256 and f3['previous_alternative_cap']==64 and f3['eligible_rule_pair_replay_upper_bound']==1286408,'expected_source_caps')
    paths={}
    for root,m in [(R2,R2P),(R3,R3P),(R2,cust),*dirs,(ROOT,f2['source']),(ROOT,f2['r1_source']),(ROOT,f2['r2_source']),(ROOT,f3['source'])]:
        for rel,h in m.items():paths[(root/rel).relative_to(ROOT).as_posix()]=h
    paths.update({p.relative_to(ROOT).as_posix():sha(p)for p in (RAW,VAL,LICENSE)})
    return paths,s2,r
def freeze_material():
    inp,_,_=historical()
    return {'schema':'folio-r3-authenticated-independent-replay-freeze-v1-reconstructed-r1','source_only_guard_pin':sha(GUARD),'sources':source_files(),'input_sha256':inp,'expected_status_counts':COUNTS,'expected_train_pair_count':1604,'expected_original_train_rows':1004,'expected_qualified_rows':978,'expected_aligned_pairs':371,'expected_rejected_pairs':1233,'independent_option_work_cap':ii.MAX_OPTION_WORK,'runtime_global_match_work_cap':ii.MAX_GUARD_WORK,'runtime_raw_rows_cap':ii.MAX_GUARD_ROWS,'opaque_stored_pair_and_inventory_never_decoded':True,'actual_train_body_decoded_only_after_explicit_frozen_authorization':True,'no_new_corpus':True,'no_actual_outputs_before_freeze':True,'private_only':True,'no_candidate_human_test':True,'no_world_commitment':True}
def exclusive(p,obj):
    data=cr.canon(obj);fd=os.open(p,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    with os.fdopen(fd,'wb')as f:f.write(data)
def freeze(out):need(not out.exists(),'private_output_path');exclusive(out,freeze_material());print(sha(out))
def compare_bytes(p,value,reason):need(p.read_bytes()==cr.canon(value),reason)
class VerifiedR3:
    def __init__(self,records,lexicon,guard,projected_sha,inventory_sha):
        self._guard=guard;self._records=records;self._lexicon=lexicon;self.projection_sha256=projected_sha;self.inventory_sha256=inventory_sha
    def propose(self,raw):return self._guard.propose(raw)
def load_verified(freeze_path,approved_sha):
    need(sha(freeze_path)==approved_sha,'freeze_sha');expected=meta(freeze_path);need(expected==freeze_material(),'freeze_changed')
    inp,s2,r=historical();v=meta(VAL)
    need(isinstance(v['text_sha256'],list)and all(isinstance(h,str)and len(h)==64 and all(c in '0123456789abcdef'for c in h)for h in v['text_sha256']),'validation_hash_scope')
    validation=set(v['text_sha256']);cust,pairs,q,exposure=cr.reconstruct(RAW.read_bytes(),validation)
    compare_bytes(R2/'custody/TRAIN-CUSTODY.json',cust,'independent_custody_bytes')
    compare_bytes(R2/'custody/ANNOTATION-PAIRS.json',pairs,'independent_pair_bytes')
    compare_bytes(R2/'custody/QUALIFICATION.json',q,'independent_qualification_bytes')
    compare_bytes(R2/'custody/PRIVATE-TRAIN-EXPOSURE.json',exposure,'independent_exposure_bytes')
    inv=ii.rebuild(pairs);compare_bytes(R3/'learning/PRIVATE-RULE-INVENTORY.json',inv,'independent_r3_inventory_bytes')
    need(inv['rule_counts']==COUNTS and inv['pair_denominator']==1604 and inv['aligned']==r['aligned'] and dict(Counter(inv['alignment_rejections'].values()))==r['alignment_rejection_counts'] and inv['confirmed_rules']==18 and inv['independent_train_replay_complete']is True,'independent_r3_aggregate')
    import importlib.util
    need(sha(GUARD)==expected['source_only_guard_pin'],'guard_source_changed')
    sp=importlib.util.spec_from_file_location('r3_exact_frozen_guard',GUARD);g=importlib.util.module_from_spec(sp);sp.loader.exec_module(g)
    records,lexicon=inv['rules'],inv['literal_lexicon'];projection=cr.digest([records,lexicon])
    try:guard=g.GuardedProjection(records,lexicon,projection,COUNTS)
    except Exception:raise cr.Refuse('guard_runtime_rejected_inventory')from None
    h=VerifiedR3(records,lexicon,guard,projection,R3P['learning/PRIVATE-RULE-INVENTORY.json'])
    return h,pairs,inv,inp
def run(freeze_path,approved_sha,out):
    need(not out.exists()and out.is_absolute()and ROOT in out.parents,'private_output_path');out.mkdir(mode=0o700,parents=False)
    h,pairs,inv,inp=load_verified(freeze_path,approved_sha);statuses=Counter();max_work=0;conditional=0
    for e in pairs:
        actual=h.propose(e['raw']);reference=ii.full_guard_reference(h._records,h._lexicon,e['raw'])
        need(cr.canon({k:v for k,v in actual.items()if k!='reason'})==cr.canon(reference),'guard_full_inventory_replay')
        status=actual['status'];need(status in ('conditional_literal_formula','unresolved_relevant_rule','ambiguous','unsupported','refused_incomplete'),'guard_unsupported_status')
        need(actual['world_commitment']is False,'guard_world_claim')
        if status=='conditional_literal_formula':
            need(e['receipt_id']not in inv['alignment_rejections'],'guard_train_formula_mismatch');need(actual['formula']==ii.normalize(ii.parse(e['formula'])),'guard_train_formula_mismatch');conditional+=1
        else:need(actual['formula']is None,'guard_world_claim')
        statuses[status]+=1;max_work=max(max_work,actual['work'])
    need(historical()[0]==inp and meta(freeze_path)==freeze_material(),'exact_no_write')
    report={'schema':'folio-r3-authenticated-independent-private-replay-v1-reconstructed-r1','actual_frozen_gate_completed':True,'freeze_sha256':approved_sha,'sealed_inventory_sha256':h.inventory_sha256,'independent_projection_sha256':h.projection_sha256,'whole_r2_custody_exact_bytes':True,'whole_premise_pair_projection_exact_bytes':True,'whole_private_exposure_exact_bytes':True,'whole_r3_inventory_exact_bytes':True,'qualified_training_pair_count':len(pairs),'alignment_rejections':len(inv['alignment_rejections']),'aligned_pairs':inv['aligned'],'complete_status_census':inv['rule_counts'],'eligible_rule_pair_replay_checks':inv['replay_match_checks'],'full_guard_train_reference_checks':len(pairs),'guard_train_status_counts':dict(statuses),'guard_conditional_exact_train_formulas':conditional,'guard_max_query_work':max_work,'no_raw_values_emitted':True,'stored_private_pairs_and_inventory_never_decoded':True,'no_new_corpus':True,'whole_source_generation_unchanged':True,'candidate_human_test':False,'world_commitment':False,'rust_integrated':False,'private_only':True}
    exclusive(out/'SUMMARY.json',report);print(sha(out/'SUMMARY.json'))
def main():
    a=argparse.ArgumentParser();sub=a.add_subparsers(dest='op',required=True);f=sub.add_parser('freeze');f.add_argument('output',type=Path);r=sub.add_parser('execute');r.add_argument('freeze',type=Path);r.add_argument('approved_freeze_sha');r.add_argument('output',type=Path);r.add_argument('--execute-frozen',action='store_true');p=a.parse_args()
    try:
        if p.op=='freeze':freeze(p.output.resolve())
        else:
            need(p.execute_frozen,'actual_requires_frozen_authorization');run(p.freeze.resolve(),p.approved_freeze_sha,p.output.resolve())
    except Exception as e:
        msg=str(e);safe=msg if msg in SAFE_FAILURES else 'private_replay_refusal';print('REFUSED:'+safe,file=sys.stderr);raise SystemExit(1)from None
if __name__=='__main__':main()
