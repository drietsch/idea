import gzip,hashlib,json,pathlib
D=pathlib.Path(__file__).parent
old=json.load(gzip.open('Rust-English-semantic-exposure-hashes-through-phase40.json.gz','rt'));t=set(old['text_sha256']);ids=set(old['id_sha256']);sha=lambda x:hashlib.sha256(x.encode()).hexdigest()
def hashes(s):
 s=s.casefold();return {sha(''.join(s.split())),sha(''.join(c for c in s if c.isalnum()))}
rows=[json.loads(l)for l in open(D/'hidden.json')if l.strip()]
novel=[r for r in rows if not hashes(r['sentence'])&t and sha(f'nlvr:hidden:{r["identifier"]}')not in ids]
with (D/'hidden-novel.json').open('w')as f:
 for r in novel:f.write(json.dumps(r,separators=(',',':'))+'\n')
print(json.dumps({'total':len(rows),'novel':len(novel),'novel_sentences':len(set(x['sentence'].casefold()for x in novel)),'overlap':len(rows)-len(novel)}))
