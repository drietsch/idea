#!/usr/bin/env python3
"""Prospective R3 cardinality-only capacity correction. No private values on import."""
import argparse,importlib.util,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("train_carrier_r2",HERE.parent/"train-schema-remediation-r2"/"remediation.py")
r2=importlib.util.module_from_spec(spec);sys.modules[spec.name]=r2;spec.loader.exec_module(r2)
from train_carrier_r2 import old,c,require,sha,digest,read,put
import frame_grammar as fg
R2_PINS={"FREEZE-R2.json":"bd91666c1814b17d6b0b728ce24e9f00e0b6271bad21a50bb514922ae6c45629",
 "custody/CUSTODY-SEALED.json":"a7d36c82ddd19273a01f2f90a3a2b7e0f0bccbcbaae91911acc558fbe3afc552",
 "custody/QUALIFICATION.json":"6a026b6a17a0be098ea91d31d2648b5651cd3a06efd27a068c582722a92d4eb1",
 "learning/SUMMARY.json":"83933ca1f3e9c803235cd99aa1a83e6ee5db8371eba976409102021494511879",
 "learning/PRIVATE-RULE-INVENTORY.json":"2ff10c97309f459bb73ba74e8c338c34ab201766eace785a2c6681f680aa8a2c"}
def sources():
    return {p.relative_to(c.ROOT).as_posix():sha(p)for p in sorted(HERE.glob("*"))if p.suffix in(".py",".md")and p.is_file()}
def check_r2(path):
    require(all(sha(path/k)==v for k,v in R2_PINS.items()),"r2_original_failure_changed")
    f=r2.check_r2(path/"FREEZE-R2.json");s=read(path/"learning/SUMMARY.json");q=read(path/"custody/QUALIFICATION.json");seal=read(path/"custody/CUSTODY-SEALED.json")
    require(s["training_inventory_status"]=="inventory_unsealed"and s["inventory_reason"]=="rule_inventory_budget"and s["confirmed_reusable"]==0 and s["independent_train_replay_complete"]is False,"not_exact_capacity_failure")
    require(s["annotation_pairs"]==q["annotation_pairs"]==seal["pair_count"]==1604 and q["qualified_rows"]==978 and q["qualified_groups"]==322,"pair_denominator_changed")
    require(q["labels_forwarded"]is False and q["validation_teacher_used"]is False and q["premises_only_teacher"]is True,"custody_contract")
    return f,seal
def bounds(n):
    require(type(n)is int and 1<=n<=fg.MAX_RECEIPTS,"pair_count_over_original_receipt_bound")
    return {"max_rules":n,"max_alternative_ast_per_frame":n,"max_receipts":fg.MAX_RECEIPTS,
       "max_tokens":fg.MAX_TOKENS,"max_symbols":fg.MAX_SYMBOLS,"max_alignment_occurrences":fg.MAX_ALIGNMENTS,
       "max_match_states_per_frame":fg.MAX_MATCH_STATES,"max_replay_checks":old.MAX_REPLAY_MATCHES}
def verify_r3(path,r2_path):
    f=read(path);r,seal=check_r2(r2_path)
    require(f["schema"]=="folio-v0-private-training-cardinality-remediation-v1"and f["source"]==sources()and f["r2_pins"]==R2_PINS,"r3_source_or_r2_pin")
    require(f["pairs_sha256"]==seal["annotation_pairs_sha256"]and f["pair_count"]==seal["pair_count"]and f["bounds"]==bounds(f["pair_count"]),"pair_or_capacity_pin")
    require(f["private_pair_values_accessed_by_implementation"]is False and f["no_new_corpus"]is True and f["training_only"]is True,"freeze_contract")
    return f
def set_bounds(n):
    b=bounds(n)
    require(fg.MAX_RULES==256 and fg.MAX_ALTERNATIVE_AST==64,"original_caps_changed")
    require(old.Grammar is fg.Grammar,"learner_module_identity")
    fg.MAX_RULES=b["max_rules"];fg.MAX_ALTERNATIVE_AST=b["max_alternative_ast_per_frame"]
    return b
def freeze(argv):
    a=argparse.ArgumentParser()
    for x in ("r2_path","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);f,seal=check_r2(p.r2_path)
    b=bounds(seal["pair_count"]);n=seal["pair_count"]
    require(n//2*n<=b["max_replay_checks"],"eligible_rule_replay_upper_bound_exceeds_original_budget")
    put(p.output,{"schema":"folio-v0-private-training-cardinality-remediation-v1","source":sources(),"r2_pins":R2_PINS,
       "pairs_sha256":seal["annotation_pairs_sha256"],"pair_count":n,"bounds":b,
       "eligible_rule_pair_replay_upper_bound":(n//2)*n,"previous_rule_cap":256,"previous_alternative_cap":64,
       "private_pair_values_accessed_by_implementation":False,"no_new_corpus":True,"training_only":True,
       "no_independent_evaluation_claim":True,"world_authority":False})
    print(sha(p.output))
def run(argv):
    a=argparse.ArgumentParser()
    for x in ("freeze","r2_path","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);f=verify_r3(p.freeze,p.r2_path)
    pairs=p.r2_path/"custody/ANNOTATION-PAIRS.json"
    require(sha(pairs)==f["pairs_sha256"],"reserved_pairs_changed")
    b=set_bounds(f["pair_count"])
    old.verify_freeze=r2.check_r2
    old.learn([str(p.r2_path/"FREEZE-R2.json"),str(p.r2_path/"custody/CUSTODY-SEALED.json"),
       str(pairs),str(p.r2_path/"custody/QUALIFICATION.json"),str(p.output)])
    put(p.output/"R3-SEALED.json",{"schema":"folio-v0-private-training-cardinality-seal-v1",
      "r3_freeze_sha256":sha(p.freeze),"r2_pins":R2_PINS,"pairs_sha256":f["pairs_sha256"],"applied_bounds":b,
      "summary_sha256":sha(p.output/"SUMMARY.json"),"inventory_sha256":sha(p.output/"PRIVATE-RULE-INVENTORY.json"),
      "private_only":True,"no_new_corpus":True,"training_only":True})
    print(sha(p.output/"R3-SEALED.json"))
def main():
    if len(sys.argv)<2:raise SystemExit("freeze|run")
    op=sys.argv.pop(1)
    if op=="freeze":freeze(sys.argv[1:])
    elif op=="run":run(sys.argv[1:])
    else:raise SystemExit("unknown mode")
if __name__=="__main__":main()
