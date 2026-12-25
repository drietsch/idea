"""Only official train_balanced_questions member and train_sceneGraphs member.
Gold semantic/annotation fields are discarded, not supplied to learner. Scene
sampling/partition by stable SHA256. Every training member question text and
ID hashed, even questions not in retained sample. No validation member read."""
import argparse,pathlib,json,gzip,zlib,hashlib,zipfile,io,os
import ijson
P=pathlib.Path(__file__).parent
def sha(x):return hashlib.sha256(x.encode()).hexdigest()
def hashes(q):
 s=q.casefold();return (sha(''.join(s.split())),sha(''.join(c for c in s if c.isalnum())))
def choose(image,mod):return int(sha('gqa:train-sample:'+image)[:8],16)%mod==0
def dev(image):return int(sha('gqa:train-dev:'+image)[:8],16)%5==0
def main():
 a=argparse.ArgumentParser();a.add_argument('--mod',type=int,default=30);a.add_argument('--prior-ledger',type=pathlib.Path,required=True);a=a.parse_args()
 # Inflate only the already verified train member, never the full archive.
 raw=P/'train-balanced.tmp.json';d=zlib.decompressobj(-15)
 with (P/'train.deflate').open('rb')as f,raw.open('wb')as g:
  while True:
   b=f.read(1024*1024)
   if not b:break
   g.write(d.decompress(b))
  g.write(d.flush())
 assert d.eof and raw.stat().st_size==812984653
 rows=[];images=set();n=0;text=set();ids=set();all_scenes=set()
 with raw.open('rb')as f:
  for qid,q in ijson.kvitems(f,''):
   image=str(q['imageId']);question=q['question'];gold=q['answer'];n+=1
   text.update(hashes(question));ids.add(sha('gqa:train:'+qid));all_scenes.add(image)
   if choose(image,a.mod):rows.append(dict(id='gqa:train:'+qid,scene=image,question=question,gold=gold));images.add(image)
 raw.unlink()
 for image in all_scenes:ids.add(sha('gqa:train:scene:'+image))
 for q in json.loads((P/'source-exposures.json').read_text()):text.update(hashes(q))
 # Include all previous exposure fingerprints; no val data in this ledger.
 old=json.load(gzip.open(a.prior_ledger,'rt'));text.update(old['text_sha256']);ids.update(old['id_sha256']);del old
 led=dict(count=len(text),id_count=len(ids),text_sha256=sorted(text),id_sha256=sorted(ids),through_phase=43,additional_train_exposure='gqa-train-balanced-all-before-phase44')
 path=pathlib.Path('Rust-English-Phase44-pretest-exposure-ledger.json.gz')
 with path.open('wb')as f:
  with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(led,separators=(',',':')).encode())
 print('All train exposure',n,len(all_scenes),'ledger',len(text),len(ids),path.stat().st_size,flush=True)
 del led,text,ids
 scenes={}
 with zipfile.ZipFile(P/'sceneGraphs.zip')as z:
  (P/'sceneGraphs-readme.txt').write_bytes(z.read('readme.txt'))
  with z.open('train_sceneGraphs.json')as f:
   for image,s in ijson.kvitems(f,''):
    if image in images:
     # Observed graph only. Keep exact node IDs, names, attributes,
     # outgoing relations and bounding boxes. No question annotation.
     scenes[image]=s
 usable=[r for r in rows if r['scene']in scenes];tr=[r for r in usable if not dev(r['scene'])];dv=[r for r in usable if dev(r['scene'])]
 assert {r['scene']for r in tr}.isdisjoint(r['scene']for r in dv)
 def write(file,rows):
  (P/file).write_text(json.dumps(dict(rows=rows,scenes={i:scenes[i]for i in sorted({r['scene']for r in rows})}),separators=(',',':'),ensure_ascii=False))
 write('train-sample.json',tr);write('dev-sample.json',dv)
 info=dict(all_train_questions=n,all_train_scenes=len(all_scenes),sample_mod=a.mod,sample_questions=len(rows),missing_scene_questions=len(rows)-len(usable),train_rows=len(tr),dev_rows=len(dv),train_scenes=len({r['scene']for r in tr}),dev_scenes=len({r['scene']for r in dv}))
 (P/'train-preflight.json').write_text(json.dumps(info,indent=2));print(info,flush=True)
if __name__=='__main__':main()
