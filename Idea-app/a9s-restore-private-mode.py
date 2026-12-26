#!/usr/bin/env python3
"""Restore owner-only modes on exact authorized private v7o recovery, not publish or authenticate any bytes."""
import argparse,os,pathlib,stat,subprocess,sys
p=argparse.ArgumentParser();p.add_argument('db',type=pathlib.Path);a=p.parse_args()
subprocess.run([sys.executable,str(pathlib.Path(__file__).parent/'a9r-application-staging'/'restore_private_mode.py'),str(a.db)],check=True)
d=pathlib.Path(str(a.db)+'.a9s-fragment-index-private');assert d.is_dir() and not d.is_symlink();assert {x.name for x in d.iterdir()}=={'PRIVATE-TYPED-INDEX.json'}
f=d/'PRIVATE-TYPED-INDEX.json';assert stat.S_ISREG(f.lstat().st_mode) and not f.is_symlink();os.chmod(d,0o700);os.chmod(f,0o600)
print('Private typed index owner-only modes restored. Rust cold index integrity and optional full audit remain required.')
