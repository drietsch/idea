#!/usr/bin/env python3
"""Authenticated loopback transport on exact disposable graph; no rendered browser QA."""
import json,pathlib,subprocess,re,urllib.request,urllib.error,time,hashlib,sys,socket
P=pathlib.Path;b=P(sys.argv[1]).resolve();db=P(sys.argv[2]).resolve();out=P(sys.argv[3]);out.mkdir(exist_ok=False);prior=json.load(P(sys.argv[4]).open())['result'];defhash=lambda x:hashlib.sha256(x).hexdigest()
def filehash(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for x in iter(lambda:f.read(1<<20),b''):h.update(x)
 return h.hexdigest()
def files():return {str(p.relative_to(db.parent)):(p.lstat().st_mode & 0o7777,filehash(p))for p in db.parent.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
old=files();s=socket.socket();s.bind(('127.0.0.1',0));port=s.getsockname()[1];s.close();url=f'http://127.0.0.1:{port}';p=subprocess.Popen([str(b),str(db),'web',str(port)],stdout=subprocess.PIPE,stderr=subprocess.PIPE);rows=[]
try:
 for _ in range(80):
  try:page=urllib.request.urlopen(url+'/',timeout=2).read().decode();break
  except Exception:time.sleep(.25)
 else:raise RuntimeError('loopback HTTP never ready')
 assert all(x in page for x in ('a9u-compose-text','a9u-catalog-status','a9u-compose-propose','a9u-compose-replay'));tok=re.search(r'<meta name="idea-session" content="([0-9a-f]{64})"',page).group(1)
 js=urllib.request.urlopen(url+'/app.js',timeout=10).read();assert b'a9u-compose-replay' in js and b'a9u-compose-propose' in js
 def call(op,expect_http=200,**kw):
  req=urllib.request.Request(url+'/api',data=json.dumps({'op':op,**kw}).encode(),headers={'Origin':url,'X-IDEA-Token':tok,'Content-Type':'application/json'})
  try:
   with urllib.request.urlopen(req,timeout=240)as r:status=r.status;d=json.load(r)
  except urllib.error.HTTPError as e:status=e.code;d=json.load(e)
  assert status==expect_http,(op,status,d.get('error'));assert d['ok']==(status==200);rows.append({'operation':op,'http':status,'status':d.get('result',{}).get('status'),'receipt_sha256':defhash(json.dumps(d,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode())});return d.get('result')
 for name in ('wrapper','star'):
  x=call('a9t-'+name+'-status');assert x['runtime_exact_payload_and_witness_layout_verified'] and not x['runtime_original_corpus_replayed']
 proto=P('Idea-app/a9r-application-staging/AUTHORED-ACTUAL-PROBE-PROTOCOL.json');assert filehash(proto)=='072c72a4dc633391af428570874ebe55d51386448e82b2c9dc254357d6ee4389';q=json.load(proto.open())['questions'][0];x=call('a9u-compose-propose',text=q);assert x==prior and not x['human_semantics_acquired'] and not x['scope_verified'] and not x['world_commitment'];y=call('a9u-compose-replay',text=q,receipt=x);assert y['status']=='verified_exact_current_compositional_receipt'
 for op in ('a9t-wrapper-register','a9t-star-register','scope-behavior-controller-run','scope-behavior-catalog','a9t-warm-compose-propose','a9s-catalog-build'):
  call(op,expect_http=400,request={})
finally:
 p.terminate();p.communicate(timeout=30)
assert files()==old,'read-only loopback changed private files';data={'scope':'real authenticated loopback HTTP protocol, not rendered browser QA','http_receipts':rows,'exact_prior_cli_proposal_equal':True,'graph_sidecar_files_unchanged':len(old),'embedded_app_js_sha256':defhash(js),'offline_or_nonallowlisted_denied':6};(out/'SUMMARY.json').write_text(json.dumps(data,sort_keys=True,indent=2));print(json.dumps(data))
