#!/usr/bin/env python3
"""Private exposure ledger only; never publishes text/rows or a private inventory."""
import argparse,hashlib,json,pathlib,os
D=lambda s:hashlib.sha256(s.encode('utf-8')).hexdigest()
def add(texts,ids,s):
    n=s.casefold();texts.update(D(x) for x in (''.join(n.split()),''.join(x for x in n if x.isalnum())) if x);ids.add(D(s))
def main():
    p=argparse.ArgumentParser();p.add_argument('train',type=pathlib.Path);p.add_argument('derived_directory',type=pathlib.Path);p.add_argument('source_paths',nargs='+',type=pathlib.Path);p.add_argument('--output',required=True,type=pathlib.Path);a=p.parse_args()
    texts=set();ids=set()
    def walk(v):
        if isinstance(v,str):add(texts,ids,v)
        elif isinstance(v,list):
            for x in v:walk(x)
        elif isinstance(v,dict):
            for k,x in v.items():add(texts,ids,k);walk(x)
    t=a.train.read_bytes();assert hashlib.sha256(t).hexdigest()=='d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143'
    for line in t.decode().splitlines():
        # Prior TRAIN data only. Re-hash exact comments/row fields as well as
        # source text and sentence/document identifiers to cover this scanner's
        # newly materialized dependency.
        if line.startswith('# text = '):add(texts,ids,line[len('# text = '):])
        elif line.startswith('#'):
            if ' = ' in line:add(texts,ids,line.split(' = ',1)[1])
        elif line.strip():
            for cell in line.split('\t'):add(texts,ids,cell)
    for name in ('PRIVATE-WRAPPERS.json','PRIVATE-EXCLUSIONS.json','AGGREGATE.json'):
        f=a.derived_directory/name;b=f.read_bytes();add(texts,ids,hashlib.sha256(b).hexdigest());walk(json.loads(b))
    for path in a.source_paths:
        b=path.read_bytes();add(texts,ids,hashlib.sha256(b).hexdigest());
        for line in b.decode().splitlines():add(texts,ids,line)
    data={'scope':'A9t wrapper TRAIN literal acquisition (previously exposed input), complete private derived inventory, authored source and tests; no new human corpus access','text_sha256':sorted(texts),'id_sha256':sorted(ids),'count':len(texts),'id_count':len(ids)}
    fd=os.open(a.output,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    with os.fdopen(fd,'w') as f:json.dump(data,f,sort_keys=True,separators=(',',':'))
    print(len(texts),len(ids),hashlib.sha256(a.output.read_bytes()).hexdigest())
if __name__=='__main__':main()
