#!/usr/bin/env python3
"""Prospective negative: absence receipt may not be verified as source artifact."""
import argparse,json,subprocess
from pathlib import Path
def main():
 a=argparse.ArgumentParser()
 for k in ('exe','db','receipt'):a.add_argument('--'+k,type=Path,required=True)
 a.add_argument('--execute-frozen',action='store_true');a=a.parse_args()
 if not a.execute_frozen or a.receipt.exists():raise RuntimeError('fresh frozen fixture required')
 key='0'*64
 r=subprocess.run([str(a.exe),str(a.db),'verbnet-prior-lookup-hash',key],capture_output=True,check=True)
 v=json.loads(r.stdout)
 if v['status']!='not_registered':raise RuntimeError('fixture already has prior')
 a.receipt.write_text(json.dumps(v,sort_keys=True))
 r=subprocess.run([str(a.exe),str(a.db),'verbnet-prior-verify',key,str(a.receipt)],capture_output=True)
 if r.returncode==0:raise RuntimeError('absence receipt verified as source authority')
 print('unregistered receipt correctly refused')
if __name__=='__main__':main()
