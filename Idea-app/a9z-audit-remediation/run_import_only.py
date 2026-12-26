#!/usr/bin/env python3
"""Import-only remediation for frozen A9z runner/auditor.
The original audit module neglected to import json, before any teacher or heldout
calls. No source/candidate/teacher/prediction or evidence changes are made.
"""
import hashlib
import json
from pathlib import Path
import runpy
import sys

ROOT=Path(__file__).resolve().parents[2]
STAGE=ROOT/'Idea-app/a9z-staging/integration'
EXPECTED='f4ff60913296fb87a6a7fc5849f0dec071c468564f3d026ec4b9d968637c454c'
# The exact original source is pinned by FROZEN-ACTUAL.json as well.
_ORIG_SHA=hashlib.sha256((STAGE/'audit.py').read_bytes()).hexdigest()
assert _ORIG_SHA==EXPECTED, 'original frozen audit source changed'
sys.path.insert(0,str(STAGE))
import audit
assert not hasattr(audit,'json'), 'expected missing import not reproduced'
audit.json=json
assert len(sys.argv)>1 and sys.argv[1] in ('actual_store.py','postaudit.py','root-check')
entry=sys.argv.pop(1)
if entry=='root-check':
    with open(sys.argv[1]) as f: state=json.load(f)
    audit.verify_state_hashes(state)
    print('Captured preteaching typed root/history hashes exact')
else:
    sys.argv[0]=str(STAGE/entry)
    runpy.run_path(sys.argv[0],run_name='__main__')
