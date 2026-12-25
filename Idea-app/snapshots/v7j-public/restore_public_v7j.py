#!/usr/bin/env python3
"""Strict archive or transport-part restore; no corpus fetch or training."""
import pathlib,hashlib,zipfile,argparse,json,time,subprocess
from package_public_v7j import digest,BASE_LOGICAL,FINAL_LOGICAL
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('manifest',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('idea',type=pathlib.Path);p.add_argument('--parts',action='store_true');a=p.parse_args();t=time.monotonic()
 m=json.loads(a.manifest.read_text());assert m['name']=='v7j-public' and m['logical_main_graph']==FINAL_LOGICAL
 zpath=a.manifest.parent/m['archive']['file']
 if a.parts:
  zpath=a.out.parent/(a.out.name+'.reassembled.zip')
  with zpath.open('xb') as f:
   for item in m['archive']['parts']:
    part=a.manifest.parent/item['file'];assert part.stat().st_size==item['bytes'] and digest(part)==item['sha256']
    f.write(part.read_bytes())
 assert zpath.stat().st_size==m['archive']['bytes'] and digest(zpath)==m['archive']['sha256']
 a.out.mkdir(parents=True,exist_ok=False)
 with zipfile.ZipFile(zpath) as z:
  assert len(z.namelist())==19 and sorted(z.namelist())==sorted(x['path'] for x in m['files']) and z.testzip() is None
  for f in m['files']:
   path=pathlib.PurePosixPath(f['path']);assert not path.is_absolute() and '..' not in path.parts
   d=z.read(f['path']);assert len(d)==f['bytes'] and hashlib.sha256(d).hexdigest()==f['sha256'];dst=a.out/f['path'];dst.parent.mkdir(parents=True,exist_ok=True);dst.write_bytes(d)
 audit=json.loads(subprocess.run([str(a.idea.resolve()),str((a.out/'idea.grafeo').resolve()),'snapshot-audit'],check=True,capture_output=True,text=True).stdout)
 assert audit['records']==FINAL_LOGICAL['records'] and audit['logical_sha256']==FINAL_LOGICAL['sha256']
 print(json.dumps({'status':'passed','mode':'parts' if a.parts else 'ZIP','files_verified':19,'archive_sha256':m['archive']['sha256'],'logical_main_graph':FINAL_LOGICAL,'wall_seconds':round(time.monotonic()-t,3)},indent=2))
if __name__=='__main__':main()
