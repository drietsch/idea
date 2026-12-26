#!/usr/bin/env python3
"""Independent verifier negative controls on a disposable directory copy."""
import argparse,hashlib,json,os,pathlib,subprocess,sys,tempfile
def digest(path):
 with path.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def main():
 p=argparse.ArgumentParser()
 for k in ('target','producer','independent','denominator','index','contract'):p.add_argument(k,type=pathlib.Path)
 a=p.parse_args()
 before=digest(a.target)
 with tempfile.TemporaryDirectory() as work:
  clone=pathlib.Path(work)/'omitted.json'
  data=json.loads(a.target.read_bytes())
  data['entries'].pop(next(iter(data['entries'])))
  with os.fdopen(os.open(clone,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w')as f:
   json.dump(data,f,sort_keys=True,separators=(',',':'),ensure_ascii=False);f.write('\n')
  command=[sys.executable,str(pathlib.Path(__file__).with_name('audit.py')),str(clone)]
  command += list(map(str,[a.producer,a.independent,a.denominator,a.index,a.contract]))
  result=subprocess.run(command,capture_output=True)
  if result.returncode==0 or b'complete exact directory set' not in result.stderr:raise RuntimeError('omission not rejected at complete directory set')
  if digest(a.target)!=before:raise RuntimeError('original changed')
  print(json.dumps({'omitted_body_refused':True,'original_unchanged':True,'authority':False},sort_keys=True))
if __name__=='__main__':main()
