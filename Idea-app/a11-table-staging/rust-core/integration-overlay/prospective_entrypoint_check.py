#!/usr/bin/env python3
"""Future frozen actual typed-entrypoint gate on a disposable graph.
Not executed by source staging. No dataset, Gold SQL, English parser or network.
Only exact independent authored fixture digest is accepted."""
import argparse,hashlib,json,pathlib,subprocess,tempfile
FIXTURE_SHA='6d10661b10d4013ecf99f508ddbc2792c5546f4250e2304cfb4d3a133eb6cc66'
def h(p):return hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
def enc(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def sha(v):return hashlib.sha256(enc(v)).hexdigest()
def need(ok,why):
 if not ok:raise RuntimeError(why)
def graph(dir):
 out={}
 for p in sorted(dir.rglob('*')):
  if p.is_symlink():raise RuntimeError('disposable graph directory contains symlink')
  if p.is_file()and not p.name.endswith('.idea.lock'):out[str(p.relative_to(dir))]=[h(p),p.stat().st_mode&0o777]
 return out
def cli(bin,db,*args):
 p=subprocess.run([str(bin),str(db),*map(str,args)],capture_output=True,check=True,timeout=300)
 return json.loads(p.stdout)
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=pathlib.Path);p.add_argument('db',type=pathlib.Path);p.add_argument('fixture',type=pathlib.Path);p.add_argument('--binary-sha256',required=True);p.add_argument('--disposable-graph-dir',required=True,type=pathlib.Path);a=p.parse_args()
 a.binary=a.binary.resolve();a.db=a.db.resolve();g=a.disposable_graph_dir.resolve();need(a.db.parent==g,'db must be in explicit disposable graph directory');need(h(a.binary)==a.binary_sha256,'frozen binary SHA mismatch');need(h(a.fixture)==FIXTURE_SHA,'not exact authored-only fixture')
 rows=[json.loads(line)for line in a.fixture.open()];need(len(rows)==8240,'incomplete generated authored fixture');need([x['sequence']for x in rows]==list(range(len(rows))),'fixture sequence mismatch')
 # Fixed direct + invalid + tamper subset, not selected by output.
 cases=[r for r in rows if r['kind']!='valid'or r.get('phase')=='direct'];need(sum(r['kind']=='valid'for r in cases)==28 and sum(r['kind']=='invalid'for r in cases)==9 and sum(r['kind']=='tamper'for r in cases)==3,'fixed case denominator')
 before=graph(g);logical_before=cli(a.binary,a.db,'question-inventory');need(graph(g)==before,'initial inventory wrote graph bytes')
 proc=subprocess.Popen([str(a.binary),str(a.db),'a11-table-serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 measured=[]
 def rpc(req=None,raw=None):
  pre=graph(g);proc.stdin.write((enc(req)if raw is None else raw)+b'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());need(graph(g)==pre,'read-only request mutated graph/companion bytes or modes');measured.append({'ok':r.get('ok'),'op':req.get('op')if req else 'transport'});return r
 try:
  first=None
  for r in cases:
   if r['kind']=='valid':
    out=rpc({'op':'a11-table-eval','table':r['table'],'query':r['query']});need(out.get('ok')is True,'valid typed service query refused');v=out['result'];need(v['result']==r['result']and v['receipt_sha256']==r['receipt_sha256'],'native full typed receipt differs');
    if first is None:first=(r,v)
   elif r['kind']=='invalid':
    out=rpc({'op':'a11-table-eval','table':r['table'],'query':r['query']});need(out.get('ok')is True and out['result']['status']=='abstain_unsupported_or_incomplete'and out['result']['result']is None,'invalid table/query acquired authority')
   else:
    out=rpc({'op':'a11-table-verify','table':r['table'],'query':r['query'],'receipt':r['provided']});need(out.get('ok')is False,'tampered stale receipt verified')
  r,v=first;ver=rpc({'op':'a11-table-verify','table':r['table'],'query':r['query'],'receipt':v});need(ver.get('ok')is True and ver['result']['receipt_sha256']==v['receipt_sha256'],'exact current receipt did not verify')
  need(rpc(raw=b'{"op":"a11-table-eval","op":"a11-table-verify","table":{},"query":{}}').get('ok')is False,'duplicate fields accepted')
  need(rpc({'op':'a11-table-eval','table':r['table'],'query':r['query'],'answer':True}).get('ok')is False,'extra authority field accepted')
  need(rpc({'op':'evidence-apply','id':'forbidden','mutation':{}}).get('ok')is False,'mutation route admitted')
  need(rpc(raw=b'x'*(4*1024*1024+1)).get('ok')is False,'oversized line admitted')
  need(rpc({'op':'a11-table-eval','table':r['table'],'query':r['query']})['result']==v,'bounded transport failed to recover exact receipt')
 finally:
  proc.stdin.close();proc.wait(timeout=300)
 need(proc.returncode==0,'typed table service did not close')
 with tempfile.TemporaryDirectory() as d:
  d=pathlib.Path(d);(d/'table.json').write_bytes(enc(r['table']));(d/'query.json').write_bytes(enc(r['query']));(d/'receipt.json').write_bytes(enc(v));pre=graph(g)
  need(cli(a.binary,a.db,'a11-table-eval',d/'table.json',d/'query.json')==v,'direct CLI differs from service');need(graph(g)==pre,'typed eval CLI mutated graph')
  need(cli(a.binary,a.db,'a11-table-verify',d/'table.json',d/'query.json',d/'receipt.json')['receipt_sha256']==v['receipt_sha256'],'direct CLI verify mismatch');need(graph(g)==pre,'typed verify CLI mutated graph')
 logical_after=cli(a.binary,a.db,'question-inventory');need(logical_before==logical_after and graph(g)==before,'overall logical/physical graph changed')
 print(json.dumps({'schema':'idea-a11-authored-typed-entrypoint-result-v1','actual_dataset_accessed':False,'actual_human_questions':0,'source_fixture_sha256':FIXTURE_SHA,'binary_sha256':a.binary_sha256,'typed_direct_cases':28,'typed_invalid_refusals':9,'tampered_receipt_refusals':3,'service_request_count':len(measured),'direct_cli_checks':2,'physical_companion_bytes_and_modes_unchanged':True,'logical_inventory_unchanged':True,'logical_sha256':logical_before['logical_sha256'],'records':logical_before['record_count'],'writes':0,'human_semantics_acquired':False},indent=2,sort_keys=True))
if __name__=='__main__':main()
