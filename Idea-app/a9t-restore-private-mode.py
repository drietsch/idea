#!/usr/bin/env python3
"""Restore owner-only modes on exact authorized private v7p recovery only."""
import argparse,os,pathlib,stat,subprocess,sys
p=argparse.ArgumentParser();p.add_argument('db',type=pathlib.Path);a=p.parse_args()
subprocess.run([sys.executable,str(pathlib.Path(__file__).parent/'a9s-restore-private-mode.py'),str(a.db)],check=True)
for suffix,name in [('.a9t-wrapper-private','PRIVATE-WRAPPERS.json'),('.a9t-star-private','PRIVATE-STARS.json')]:
 d=pathlib.Path(str(a.db)+suffix);assert d.is_dir() and not d.is_symlink();assert {x.name for x in d.iterdir()}=={name,'EWT-LICENSE.txt'}
 os.chmod(d,0o700)
 for f in d.iterdir():assert stat.S_ISREG(f.lstat().st_mode) and not f.is_symlink();os.chmod(f,0o600)
print('Private component catalogue owner-only modes restored. Rust exact pinned validation still required.')
