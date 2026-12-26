#!/usr/bin/env python3
"""All bytes are invented; six matched runs per profile, all six order permutations.
No app, actual private graph, user files, or privileges required."""
import argparse,pathlib,subprocess,time,hashlib,json,statistics,os
P=pathlib.Path
def run(binary,data):
    st=time.monotonic_ns();v=subprocess.check_output([binary,data],text=True,timeout=240).strip();wall=time.monotonic_ns()-st
    digest,n,s=v.split();return {'sha256':digest,'bytes':int(n),'stream_hash_ns':int(s),'process_wall_ns':wall}
def main():
 p=argparse.ArgumentParser();p.add_argument('unopt',type=P);p.add_argument('only',type=P);p.add_argument('opt',type=P);p.add_argument('output_dir',type=P);a=p.parse_args()
 a.output_dir.mkdir(exist_ok=False,parents=True);data=a.output_dir/'invented-128mib.bytes';h=hashlib.sha256()
 # Determininistic changing bytes, no external or private input.
 block=bytes((17*i+31)%251 for i in range(1<<20))
 with data.open('xb') as f:
  for i in range(128):
   b=i.to_bytes(8,'big')+block[8:];f.write(b);h.update(b)
 expected=h.hexdigest()
 assert data.stat().st_size==128*1024*1024
 # Independently validate exact bytes and warm file system cache without
 # privileges. Starting cache state is not represented as cold storage.
 assert subprocess.check_output(['sha256sum',str(data)],text=True).split()[0]==expected
 modes={'dev':a.unopt.resolve(),'sha-only':a.only.resolve(),'sha-opt':a.opt.resolve()};rows=[]
 import itertools
 for i,order in enumerate(itertools.permutations(('dev','sha-only','sha-opt'))):
  for mode in order:
   r=run(modes[mode],data);assert r['sha256']==expected and r['bytes']==134217728
   rows.append({'pair':i,'mode':mode,**r});print(rows[-1],flush=True)
 def summary(mode):
  v=[r['stream_hash_ns']/1e9 for r in rows if r['mode']==mode]
  return {'runs':len(v),'min_s':min(v),'median_s':statistics.median(v),'max_s':max(v)}
 out={'schema':'idea-a9u-invented-sha-profile-comparison-v1','sha256':expected,'bytes':data.stat().st_size,
      'rows':rows,'dev':summary('dev'),'sha-only':summary('sha-only'),'sha-opt':summary('sha-opt'),'private_input_used':False,'actual_app_measured':False,'os_cache':'warmed with sha256sum; no root cache flush'}
 out['median_ratio_sha_only']=out['dev']['median_s']/out['sha-only']['median_s'];out['median_ratio_all_hash_dependencies']=out['dev']['median_s']/out['sha-opt']['median_s'];(a.output_dir/'SUMMARY.json').write_text(json.dumps(out,indent=2));print(json.dumps(out))
if __name__=='__main__':main()
