"""Filter raw split against full prior exposure ledger and this run's earlier splits."""
import json,gzip,hashlib,sys,pathlib
D=pathlib.Path(__file__).parent
split=sys.argv[1]
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase39.json.gz','rt'))
t=set(old['text_sha256']);ids=set(old['id_sha256'])
sha=lambda x:hashlib.sha256(x.encode()).hexdigest()
def hashes(s):
 s=s.casefold();return {sha(''.join(s.split())),sha(''.join(c for c in s if c.isalnum()))}
def rows(file):
 return [json.loads(l)for l in open(file) if l.strip()]
for prior in ['train']+(['dev'] if split=='test' else []):
 for r in rows(D/f'{prior}.json'):
  t.update(hashes(r['sentence']));ids.add(sha(f'nlvr:{prior}:{r["identifier"]}'))
r=rows(D/f'{split}.json');out=[x for x in r if not hashes(x['sentence'])&t and sha(f'nlvr:{split}:{x["identifier"]}') not in ids]
with (D/f'{split}-novel.json').open('w')as f:
 for x in out:f.write(json.dumps(x,separators=(',',':'))+'\n')
print(json.dumps({'split':split,'source_rows':len(r),'novel_rows':len(out),'novel_sentences':len(set(x['sentence'].casefold()for x in out)),'overlap_rows':len(r)-len(out)}))
