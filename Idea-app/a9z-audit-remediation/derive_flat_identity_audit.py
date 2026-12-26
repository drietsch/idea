#!/usr/bin/env python3
"""Lossless flat-field view of an already complete independently audited A9z result.
No new prediction, benchmark choice, or Store access."""
import argparse
import json
from pathlib import Path

def flat(report):
    assert report['schema']=='a9z-independent-complete-actual-audit-v1' and report['full_actual_gate_completed'] is True
    assert report['actual_control_count']==52 and report['actual_A8_observed']==report['actual_A8_correct']==report['cold_exact_receipts']==24
    g=report['finite_gate'];rows=report['all_finite_groups']
    assert len(rows)==6 and g['total']==sum(x['denominator']for x in rows)==4284720
    assert g['correct']==sum(x['correct']for x in rows)==g['answered']==sum(x['answered']for x in rows)==g['total'] and g['wrong_answered']==0
    values={'all_finite_rows':g['total'],'finite_correct':g['correct'],'finite_answered':g['answered'],'finite_wrong_answered':g['wrong_answered']}
    for k,v in values.items():assert k not in report or report[k]==v
    return {**report,**values}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('complete_audit',type=Path);a=p.parse_args()
    print(json.dumps(flat(json.loads(a.complete_audit.read_text())),sort_keys=True,indent=2))
