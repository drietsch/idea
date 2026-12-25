"""CLEVR-Humans CC BY 4.0, Stanford and Facebook official distributions.
Training train/dev only before freeze, hold out by original scene image ID.
Validation read only using explicit --mode test after immutable preregistration.
No synthetic question member is accessed. Project positions into camera-right
and camera-behind axes, units micro-world; the provided relationship lists
serve as observed scene relations (not gold programs)."""
import argparse,zipfile,json,hashlib,pathlib,gzip,collections
P=pathlib.Path(__file__).parent
def hash_text(t):
 s=t.casefold()
 return [hashlib.sha256(''.join(s.split()).encode()).hexdigest(),hashlib.sha256(''.join(c for c in s if c.isalnum()).encode()).hexdigest()]
def idhash(s):return hashlib.sha256(s.encode()).hexdigest()
def dataset(split):
 with zipfile.ZipFile(P/'CLEVR-Humans.zip')as z:
  q=json.loads(z.read(f'CLEVR-Humans/CLEVR-Humans-{split}.json'))['questions']
 wanted={x['image_index']for x in q}
 with zipfile.ZipFile(P/'CLEVR_v1.0_no_images.zip')as z:
  scenes=json.loads(z.read(f'CLEVR_v1.0/scenes/CLEVR_{split}_scenes.json'))['scenes']
  (P/'CLEVR-LICENSE.txt').write_bytes(z.read('CLEVR_v1.0/LICENSE.txt'))
  (P/'CLEVR-COPYRIGHT.txt').write_bytes(z.read('CLEVR_v1.0/COPYRIGHT.txt'))
 scenes={s['image_index']:s for s in scenes if s['image_index']in wanted}
 assert wanted==set(scenes)
 out={}
 for i,s in scenes.items():
  objs=[]
  for j,o in enumerate(s['objects']):
   def proj(axis):return round(sum(x*y for x,y in zip(o['3d_coords'],s['directions'][axis]))*1e6)
   objs.append(dict(id=j,shape=o['shape'],color=o['color'],material=o['material'],size=o['size'],point=[proj('right'),proj('behind'),2 if o['size']=='large'else 1]))
  # Relations are from reference j to matching object k.
  out[i]=dict(objects=objs,relations=s['relationships'])
 rows=[dict(id=f'clevr-humans:{split}:{i}',scene=x['image_index'],question=x['question'],gold=x['answer'])for i,x in enumerate(q)]
 return rows,out
def write(name,rows,scenes):
 d=dict(rows=rows,scenes={str(i):scenes[i] for i in sorted({r['scene'] for r in rows})})
 (P/name).write_text(json.dumps(d,separators=(',',':'),ensure_ascii=False))
def main():
 a=argparse.ArgumentParser();a.add_argument('--mode',choices=['train','test'],required=True);a.add_argument('--ledger',type=pathlib.Path);a=a.parse_args()
 if a.mode=='train':
  rows,scenes=dataset('train')
  # Stratification is unnecessary; partition all paraphrases from same image together.
  is_dev=lambda i:int(idhash(f'clevr-humans:train:scene:{i}')[:8],16)%5==0
  train=[r for r in rows if not is_dev(r['scene'])];dev=[r for r in rows if is_dev(r['scene'])]
  assert not ({x['scene']for x in train}&{x['scene']for x in dev})
  write('train.json',train,scenes);write('dev.json',dev,scenes)
  (P/'train-all-exposures.json').write_text(json.dumps([{'id':r['id'],'scene':r['scene'],'question':r['question']}for r in rows],separators=(',',':')))
  counts={'train_rows':len(train),'dev_rows':len(dev),'train_scenes':len({r['scene']for r in train}),'dev_scenes':len({r['scene']for r in dev})};print(counts)
 else:
  assert a.ledger is not None
  rows,scenes=dataset('val')
  prior=json.load(gzip.open(a.ledger,'rt'));texts=set(prior['text_sha256']);ids=set(prior['id_sha256']);del prior
  train=json.loads((P/'train-all-exposures.json').read_text())
  for r in train:texts.update(hash_text(r['question']));ids.add(idhash(r['id']))
  for x in json.loads((P/'pretest-exposures.json').read_text()):texts.update(hash_text(x))
  if (P/'diagnostic.json').exists():
   for r in json.loads((P/'diagnostic.json').read_text())['rows']:texts.update(hash_text(r['question']));ids.add(idhash(r['id']))
  # No scene with an identical original structured scene fingerprint across partitions.
  train_scenes=set()
  for name in ['train.json','dev.json']:
   for s in json.loads((P/name).read_text())['scenes'].values():
    train_scenes.add(idhash(json.dumps(s,sort_keys=True,separators=(',',':'))))
  duplicate_scenes={i for i,s in scenes.items()if idhash(json.dumps(s,sort_keys=True,separators=(',',':')))in train_scenes}
  novel=[r for r in rows if not any(h in texts for h in hash_text(r['question'])) and idhash(r['id'])not in ids and r['scene']not in duplicate_scenes]
  write('val-full.json',rows,scenes);write('val-novel.json',novel,scenes)
  (P/'val-all-exposures.json').write_text(json.dumps([{'id':r['id'],'scene':r['scene'],'question':r['question']}for r in rows],separators=(',',':')))
  print({'full_rows':len(rows),'novel_rows':len(novel),'full_scenes':len(scenes),'novel_scenes':len({x['scene']for x in novel}),'duplicate_scenes':len(duplicate_scenes)})
if __name__=='__main__':main()
