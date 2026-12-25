"""Independent audit of licensed official WordNet 3.0 source and the
app's verified import manifest; also record newly exposed lexical text.
No neural model, no external benchmark access."""
import argparse,collections,hashlib,json,re
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("root",type=Path);p.add_argument("manifest",type=Path)
p.add_argument("--out",type=Path);p.add_argument("--exposure",type=Path)
a=p.parse_args()
manifest=json.loads(a.manifest.read_text())["preteach"]
source=a.root/"dict"
senses=set();words=set();members=set();pointers=[];morph=set();gloss_count=frames=0
text=set();ids=set();counts=collections.Counter()
def h(s):return hashlib.sha256(s.encode()).hexdigest()
def exposed(s):
 s=s.casefold();text.update((h("".join(s.split())),h("".join(c for c in s if c.isalnum()))))
for name,pos in (("noun","n"),("verb","v"),("adj","a"),("adv","r")):
 for line in (source/f"data.{name}").read_text().splitlines():
  if not line or not line[0].isdigit():continue
  left,gloss=line.split("|",1);t=left.split();sid=pos+":"+t[0]
  assert sid not in senses;senses.add(sid);ids.add(h("wordnet3.0:"+sid))
  if gloss.strip():gloss_count+=1
  exposed(gloss.strip())
  for example in re.findall(r'"([^"]+)"',gloss):exposed(example)
  for part in gloss.split(";"):
   if part.strip():exposed(part.strip().strip('"'))
  n=int(t[3],16)
  for i in range(n):
   lemma=t[4+2*i].lower();words.add(lemma);members.add((lemma,sid))
  start=4+2*n;k=int(t[start])
  for i in range(k):
   symbol,offset,other,wordidx=t[start+1+4*i:start+5+4*i]
   pointers.append((sid,("a"if other=="s"else other)+":"+offset,symbol,wordidx));counts[symbol]+=1
  if name=="verb":frames+=int(t[start+1+4*k])
 for line in (source/f"{name}.exc").read_text().splitlines():
  t=line.split()
  if len(t)>=2:morph.add((pos,t[0].lower()))
assert all(t in senses for _,t,_,_ in pointers)
actual={"synsets":len(senses),"glosses":gloss_count,"lexemes":len(words),"sense_memberships":len(members),"typed_pointers":len(pointers),"morphological_exceptions":len(morph),"verb_frames":frames}
assert all(manifest[k]==v for k,v in actual.items()),(actual,manifest)
for name,expected in manifest["source_files"].items():
 path=a.root/"LICENSE" if name=="LICENSE" else source/name
 assert hashlib.sha256(path.read_bytes()).hexdigest()==expected
out={"counts":actual,"pointer_symbols":dict(sorted(counts.items())),"source_verified":True,"text_exposure_hashes":len(text),"id_exposure_hashes":len(ids)}
print(json.dumps(out,indent=2))
if a.out:a.out.write_text(json.dumps(out,indent=2)+"\n")
if a.exposure:a.exposure.write_text(json.dumps({"namespace":"wordnet3.0-full-lexical-preteach","normalization":"phase45 compact and alnum casefold SHA256","text_sha256":sorted(text),"id_sha256":sorted(ids),"base":"A3 delta plus immutable Phase45 ledger; combine union before new independent benchmark filtering"},separators=(",",":")))
