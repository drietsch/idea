# Source serialization adapter only: official English test encodes offset
# integers as decimal strings, whereas official trial uses JSON integers.
# No model, source records, labels, eligibility or inference settings change.
import json,pathlib,hashlib
D=pathlib.Path(__file__).parent
p=D/'test-original-offset-types.json';raw=p.read_bytes();m=json.load(open(D/'test-meta.json'));assert hashlib.sha256(raw).hexdigest()==m['test_sha256'];a=json.loads(raw);before=[(x['id'],x['sentence1'],x['sentence2'],x['lemma'],x['pos'],x['tag'])for x in a];adapted=0
for x in a:
 for k in ('start1','end1','start2','end2'):
  v=x[k];assert isinstance(v,int)or(isinstance(v,str)and v.isdecimal()),(x['id'],k,v)
  if isinstance(v,str):adapted+=1;x[k]=int(v)
assert before==[(x['id'],x['sentence1'],x['sentence2'],x['lemma'],x['pos'],x['tag'])for x in a]
q=D/'test.json';q.write_text(json.dumps(a,separators=(',',':'),ensure_ascii=False));meta={'original_sha256':hashlib.sha256(raw).hexdigest(),'normalized_sha256':hashlib.sha256(q.read_bytes()).hexdigest(),'converted_offset_fields':adapted,'rows':len(a),'note':'Lossless string-to-integer normalization; source and labels unchanged; prereg model and scoring unchanged.'};(D/'offset-adapter-meta.json').write_text(json.dumps(meta,indent=2));print(meta)
