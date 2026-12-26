#!/usr/bin/env python3
"""Run the immutable frozen batch auditor with exact declared-path remediation.
No candidate execution or graph access; both original and replacement checked.
"""
import argparse,hashlib,json,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
FROZEN=HERE.parent/'a10-staging/audit'
assert hashlib.sha256((FROZEN/'query_audit.py').read_bytes()).hexdigest()=='3fa671083dd7e5e564c24660a66213c8972639267960925b0d355f2e041aac5e'
sys.path.insert(0,str(FROZEN))
sys.path.insert(0,str(HERE))
from audit_run import audit
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('output',type=Path);a=p.parse_args()
    print(json.dumps(audit(a.output),sort_keys=True,ensure_ascii=False,indent=2))
