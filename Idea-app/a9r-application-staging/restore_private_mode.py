#!/usr/bin/env python3
"""Restore owner-only modes after authorized private graph archive extraction.
This does not fetch, publish or read source content. The actual Rust loader
still independently validates all byte fingerprints and exact registry.
"""
import argparse,os,pathlib,stat
p=argparse.ArgumentParser();p.add_argument('db',type=pathlib.Path);a=p.parse_args();d=pathlib.Path(str(a.db)+'.a9r-fragments-private')
expected={'PRIVATE-FRAGMENTS.json','AGGREGATE.json','RECEIPT.json','PRIVATE-REUSABLE-FRAGMENTS.json','PRIVATE-REUSABLE-REVIEW.json','EWT-LICENSE.txt'}
assert d.is_dir()and not d.is_symlink(),'private source sidecar directory must exist and not be a symlink'
assert {q.name for q in d.iterdir()}==expected,'unexpected private source sidecar inventory'
for q in d.iterdir():assert stat.S_ISREG(q.lstat().st_mode)and not q.is_symlink(),'private source member must be a regular file'
os.chmod(d,0o700)
for q in d.iterdir():os.chmod(q,0o600)
print('Private fragment source owner-only permissions restored; verify exact catalogue with the Rust application.')
