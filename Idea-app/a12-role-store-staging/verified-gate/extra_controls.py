"""Prospective independent fail-closed controls, separate disposable graph.
No public seed modification and no actual English/corpus.
"""
from pathlib import Path
import copy, importlib.util, json, subprocess, sys
binary,db,driver,out=map(Path,sys.argv[1:]);assert not out.exists();out.mkdir(parents=True)
spec=importlib.util.spec_from_file_location('fixture',driver);fixture=importlib.util.module_from_spec(spec);spec.loader.exec_module(fixture)
log=(out/'RPC-RECORDS.jsonl').open('w')
def raw_request(raw,ok):
 p=subprocess.run([binary,db,'a12-role-serve'],input=raw+'\n',capture_output=True,text=True,timeout=180)
 assert p.returncode==0,(p.returncode,p.stderr)
 a=json.loads(p.stdout);log.write(json.dumps({'raw_request':raw,'reply':a},sort_keys=True)+'\n');log.flush()
 assert a['ok']==ok,(raw[:100],a.get('error'))
 return a.get('result')
def rpc(q,ok=True):return raw_request(json.dumps(q),ok)
def gen():return rpc({'op':'generation'})['generation_sha256']
def call(op,name,payload=None,ok=True,g=None):
 return rpc({'op':op,'id':name,'generation_sha256':g or gen(),'payload':payload},ok)
def unchanged(op,name,payload,g=None):
 before=gen();call(op,name,payload,False,g);assert gen()==before
def duplicate(raw):
 before=gen();raw_request(raw,False);assert gen()==before
name='control'
r=fixture.root(name,['Direct','Direct']);pool=[fixture.direct('c'+str(i),[p,p]) for i,p in enumerate(fixture.P)]
base={'root':r,'pool':pool}
duplicate('{"op":"generation","op":"generation"}')
bad=copy.deepcopy(base);bad['root']['concepts'][0]['definition_pin']='a'*64;unchanged('start',name,bad)
bad=copy.deepcopy(base);bad['pool'][0]['scene']['facts'][0]['witness_sha256']='a'*64;unchanged('start',name,bad)
bad=copy.deepcopy(base);bad['pool'][0]['slots'][0]['sort']='wrong';unchanged('start',name,bad)
bad=copy.deepcopy(base);bad['pool'][0]['scene']['facts'][0]['complete_negative']=not bad['pool'][0]['scene']['facts'][0]['complete_negative'];unchanged('start',name,bad)
bad=copy.deepcopy(base);bad['root']['frame'][0]={'Slot':2};unchanged('start',name,bad)
bad=copy.deepcopy(base);bad['pool'].append(copy.deepcopy(bad['pool'][0]));unchanged('start',name,bad)
before=gen();started=call('start',name,base);assert gen()!=before and started['writes']==1
unchanged('start',name,base)
next=call('next',name)['payload'];i=next['next_experiment']['index'];assert i==0
ex=next['next_experiment']['experiment']
teacher={'id':'m0','experiment':i,'scope':ex['scene']['scope'],'experiment_sha256':next['next_experiment']['experiment_sha256'],'root_sha256':next['root_sha256'],'label':False,'supersedes':None,'authored_source':'independent_authored_fixture_teacher'}
bad=copy.deepcopy(teacher);bad['experiment']=1;unchanged('measure',name,bad)
bad=copy.deepcopy(teacher);bad['experiment_sha256']='a'*64;unchanged('measure',name,bad)
bad=copy.deepcopy(teacher);bad['authored_source']='external_live_world';unchanged('measure',name,bad)
bad=copy.deepcopy(teacher);bad['supersedes']='anything';unchanged('measure',name,bad)
got=call('measure',name,teacher);assert got['writes']==1
unchanged('measure',name,teacher)
# Existing actual Store graph mutation outside authored-role namespace;
# never run against original seed. Current full CAS updated, but original root
# dependency generation is stale and must fail closed even with fresh CAS.
before=gen()
p=subprocess.run([binary,db,'evidence-init','a12-role-control-external'],capture_output=True,text=True,timeout=180)
log.write(json.dumps({'external_mutation':{'op':'evidence-init','id':'a12-role-control-external'},'returncode':p.returncode,'stdout':p.stdout,'stderr':p.stderr})+'\n');log.flush()
assert p.returncode==0,(p.returncode,p.stderr)
assert gen()!=before
unchanged('status',name,None)
unchanged('next',name,None)
unchanged('measure',name,teacher)
unchanged('apply',name,pool[0])
(out/'SUMMARY.json').write_text(json.dumps({'schema':'a12-role-extra-controls-v1','duplicate_wire_refused':True,'forged_pins_refused':True,'wrong_sort_polarity_frame_pool_refused':True,'duplicate_root_refused':True,'wrong_measurement_identity_refused':True,'stale_external_generation_refused':True,'official_world_commitment':False},indent=2)+'\n')
