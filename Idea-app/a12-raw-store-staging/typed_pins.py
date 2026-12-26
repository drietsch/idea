"""Independent exact declared Rust struct serialization order, no native calls."""
import hashlib,json

def ordered(v,fields):
 keys=fields.split();assert set(v)==set(keys),(set(v),set(keys));return {k:v[k] for k in keys}
def val(v):
 if isinstance(v,dict):return {k:val(x) for k,x in sorted(v.items())}
 if isinstance(v,list):return [val(x) for x in v]
 return v
def digest(x):return hashlib.sha256(json.dumps(x,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()
def tid(x):return ordered(x,'sort id')
def scope(x):return ordered(x,'ledger world extent revision artifact_sha256 revision_sha256')
def span(x):return ordered(x,'index surface start_byte end_byte')
def concept(x):
 y=ordered(x,'id definition_pin roles kind');y['roles']=[ordered(r,'id sort')for r in y['roles']];return y
def root(x):
 y=ordered(x,'id registry_pin frame_pin frame slot_sorts concepts');y['concepts']=[concept(c)for c in y['concepts']];return y
def family(x):
 y=ordered(x,'raw spans cuts frames');y['spans']=[[span(s)for s in row]for row in y['spans']];y['cuts']=[ordered(c,'positions pattern rejection')for c in y['cuts']];frames=[]
 for fr in y['frames']:
  f=ordered(fr,'cut_index root roles');f['root']=root(f['root']);rr=ordered(f['roles'],'alternatives models');rr['alternatives']=[ordered(r,'concept program ordered_slots rejection')for r in rr['alternatives']];rr['models']=[ordered(r,'concept definition_pin program ordered_slots')for r in rr['models']];f['roles']=rr;frames.append(f)
 y['frames']=frames;return y
def inventory(x):
 y=ordered(x,'families members registry_pin hypotheses');y['families']=[family(f)for f in y['families']];y['members']=[tid(t)for t in y['members']];h=[]
 for a in y['hypotheses']:
  b=ordered(a,'frame_indices aliases model_indices');b['aliases']=[[s,tid(t)]for s,t in b['aliases']];h.append(b)
 y['hypotheses']=h;return y
def fact(x):
 y=ordered(x,'key truth witness_sha256 complete_negative');k=y['key']
 if 'Direct'in k:
  z=ordered(k['Direct'],'concept args');z['args']=[tid(t)for t in z['args']];y['key']={'Direct':z}
 else:
  z=ordered(k['EventRole'],'concept event position member');z['member']=tid(z['member']);y['key']={'EventRole':z}
 return y
def scene(x):
 y=ordered(x,'scope registry_pin domains event_domains facts');y['scope']=scope(y['scope']);y['domains']=[ordered(d,'sort members complete coverage_sha256')for d in y['domains']];y['event_domains']=[ordered(e,'concept event_ids complete coverage_sha256')for e in y['event_domains']];y['facts']=[fact(f)for f in y['facts']];return y
def pool(x):return [ordered(r,'family text scene_index')for r in x]
def cell(x):
 y=ordered(x,'key first_family first_frame_index first_model_index first_slots truth request finite_receipt');k=ordered(y['key'],'scene_index concept definition_pin program ordered_arguments');k['ordered_arguments']=[tid(t)for t in k['ordered_arguments']];y['key']=k;y['first_slots']=[tid(t)for t in y['first_slots']];y['request']=val(y['request']);y['finite_receipt']=val(y['finite_receipt']);return y
def table(x):
 y=ordered(x,'generation inventory_sha256 scene_sha256 pool_sha256 cells raw_refs reference_work proof_work');y['cells']=[cell(c)for c in y['cells']];return y
def learning(x):return ordered(x,'status raw_survivors behavior_classes next effective prefix_counts selection_work')
def saved(x):
 y=ordered(x,'id external_generation input parent inventory_sha256 scene_sha256 pool_sha256 table_sha256 proof_cell_count raw_model_count raw_reference_count parent_raw_indices prior_sha256');i=y['input']
 if 'Start'in i:
  z=ordered(i['Start'],'scope_contract raw members concepts scenes pool');z['members']=[tid(t)for t in z['members']];z['concepts']=[val(c)for c in z['concepts']];z['scenes']=[val(s)for s in z['scenes']];z['pool']=[ordered(r,'text scene_index')for r in z['pool']];y['input']={'Start':z}
 else:
  z=ordered(i['Extend'],'scope_contract parent raw scenes pool');z['scenes']=[val(s)for s in z['scenes']];z['pool']=[ordered(r,'text scene_index')for r in z['pool']];y['input']={'Extend':z}
 if y['parent'] is not None:y['parent']=ordered(y['parent'],'parent_id root_sha256 history_sha256 inventory_sha256 learning_sha256')
 return y
def teacher(x):
 y=ordered(x,'id experiment label scope experiment_sha256 root_sha256 prior_learning_sha256 authored_source supersedes');y['scope']=scope(y['scope']);return y
def measurement(x):return ordered(x,'id pool_index label supersedes teacher_sha256 pool_sha256 scene_sha256 inventory_sha256')
def entry(x):
 y=ordered(x,'teacher measurement prior_learning_sha256 learning_sha256');y['teacher']=teacher(y['teacher']);y['measurement']=measurement(y['measurement']);return y
def query(x):return {'text':x['text'],'scene':val(x['scene'])}
def audit(got):
 t=got['table'];m=got['manifest'];s=m['saved'];a=m['status']
 assert digest(inventory(got['inventory']))==t['inventory_sha256']==s['inventory_sha256']==a['inventory_sha256']
 assert digest([scene(v)for v in got['scenes']])==t['scene_sha256']==s['scene_sha256']==a['scene_sha256']
 assert digest(pool(got['pool']))==t['pool_sha256']==s['pool_sha256']==a['pool_sha256']
 assert digest(table(t))==s['table_sha256']==a['table_sha256'];assert digest(saved(s))==a['root_sha256'];assert digest(learning(got['learning']))==a['learning_sha256']
 assert digest([entry(e)for e in m['history']])==a['history_sha256'];assert t['generation']==s['external_generation']==a['external_generation_sha256'];assert digest(val(a['prior_absent_envelopes']))==s['prior_sha256']
 for e in m['history']:
  assert digest(teacher(e['teacher']))==e['measurement']['teacher_sha256'];j=e['teacher']['experiment'];p=got['pool'][j]
  x={'index':j,'text':p['text'],'scene':got['scenes'][p['scene_index']],'scene_index':p['scene_index']};assert digest(val(x))==e['teacher']['experiment_sha256'] and x['scene']['scope']==e['teacher']['scope']
  assert e['teacher']['root_sha256']==a['root_sha256'] and e['teacher']['prior_learning_sha256']==e['prior_learning_sha256'];assert e['measurement']['inventory_sha256']==t['inventory_sha256'] and e['measurement']['scene_sha256']==t['scene_sha256'] and e['measurement']['pool_sha256']==t['pool_sha256']
 return True
