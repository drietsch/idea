"""Frozen Phase 44 validation input builder. Never used before immutable
protocol/executable/graph/ledger freeze. Uses official GQA balanced val only;
reference semantic programs are sealed off from Rust's input."""
import argparse,pathlib,json,gzip,zlib,hashlib,zipfile,subprocess
import ijson
from prepare_train import hashes,sha
P=pathlib.Path(__file__).parent
def main():
 a=argparse.ArgumentParser();a.add_argument('--ledger',type=pathlib.Path,required=True);a.add_argument('--out-ledger',type=pathlib.Path,required=True);a.add_argument('--mod',type=int,default=5);a=a.parse_args()
 assert (P/'freeze.sha256').is_file()
 subprocess.run(['sha256sum','-c',str(P/'freeze.sha256')],check=True)
 old=json.load(gzip.open(a.ledger,'rt'));th=set(old['text_sha256']);ids=set(old['id_sha256']);del old
 ex=json.loads((P/'additional-pretest-exposures.json').read_text())
 for q in ex['questions']:th.update(hashes(q))
 for q in ex['question_ids']:ids.update(sha(f'gqa:{split}:'+q) for split in ('train','val'))
 for i in ex['scene_ids']:ids.update(sha(f'gqa:{split}:scene:'+i) for split in ('train','val'))
 raw=P/'val-balanced.tmp.json';d=zlib.decompressobj(-15)
 with (P/'val.deflate').open('rb') as f,raw.open('wb')as g:
  while True:
   b=f.read(1024*1024)
   if not b:break
   g.write(d.decompress(b))
  g.write(d.flush())
 assert d.eof and raw.stat().st_size==113884131
 rows=[];ref={};images=set();n=0;text=set();newids=set();all_scenes=set();seen=set();counts={}
 def inc(k):counts[k]=counts.get(k,0)+1
 with raw.open('rb')as f:
  for qid,q in ijson.kvitems(f,''):
   image=str(q['imageId']);question=q['question'];gold=q['answer'];n+=1
   hh=hashes(question);text.update(hh);newids.add(sha('gqa:val:'+qid));all_scenes.add(image)
   if int(sha('gqa:val-sample:'+image)[:8],16)%a.mod:continue
   inc('sampled')
   if sha('gqa:train:scene:'+image) in ids or sha('gqa:val:scene:'+image) in ids:inc('prior_scene');continue
   if any(x in th for x in hh):inc('prior_text');continue
   if sha('gqa:val:'+qid) in ids:inc('prior_id');continue
   if any(x in seen for x in hh):inc('duplicate_sample');continue
   seen.update(hh);qid='gqa:val:'+qid
   rows.append(dict(id=qid,scene=image,question=question,gold=gold));images.add(image)
   ref[qid]=q.get('semantic',[])
 raw.unlink()
 for image in all_scenes:newids.add(sha('gqa:val:scene:'+image))
 th.update(text);ids.update(newids)
 led=dict(count=len(th),id_count=len(ids),text_sha256=sorted(th),id_sha256=sorted(ids),through_phase=44,additional_exposure='all GQA train and val balanced question text and IDs, diagnostic strings pending merge')
 with a.out_ledger.open('wb') as f:
  with gzip.GzipFile(fileobj=f,mode='wb',mtime=0,compresslevel=3)as z:z.write(json.dumps(led,separators=(',',':')).encode())
 print('Ledger',len(th),len(ids),a.out_ledger.stat().st_size,flush=True)
 del led,th,ids,text,newids
 scenes={}
 with zipfile.ZipFile(P/'sceneGraphs.zip') as z:
  with z.open('val_sceneGraphs.json')as f:
   for image,s in ijson.kvitems(f,''):
    if image in images:scenes[image]=s
 usable=[r for r in rows if r['scene']in scenes];assert len(usable)==len(rows)
 (P/'strict-val.json').write_text(json.dumps(dict(rows=usable,scenes={i:scenes[i] for i in sorted(images)}),separators=(',',':'),ensure_ascii=False))
 (P/'val-reference-programs.json').write_text(json.dumps(ref,separators=(',',':'),ensure_ascii=False))
 info=dict(all_val_questions=n,all_val_scenes=len(all_scenes),sample_mod=a.mod,filters=counts,fresh_rows=len(usable),fresh_scenes=len(images))
 (P/'strict-val-preflight.json').write_text(json.dumps(info,indent=2));print(info,flush=True)
if __name__=='__main__':main()
