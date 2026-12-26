"""Prospective independent checker for actual staged A9z Store wire receipts.

The checker must receive immutable observed A8 artifact records, actual ledger
views and exact current A9y source-policy / A9j/A9l operator inventory receipts.
It never opens or mutates a Store. Passing authored fixture tests is not proof
of actual Grafeo integration, source authenticity, or unrestricted English.
"""
from functools import lru_cache
import hashlib
import itertools as I
from evidence_audit import (project,scope_views,require,h,InvalidEvidence,
                           typed_manifest,typed_event,expected_observation)
from oracle_audit import (canonical,digest,pool,TRAIN,POINT_TRAIN,BASE,NEW,HOLD,WINDOWS,
    PROGRAMS,MASKS,AttentionAudit,point_prediction,point_teacher,op_tables,
    actual_hypotheses,interpretations,interval_attention,hypothesis_key,hypothesis_wire,
    alias_inventory,grounded_aliases,verified_scope,complete_signature,signature_batch,
    scope_evaluation,teacher,row_bytes,agree,phrase_at,decode_model,model_maps,full_finite_audit)

def verify_commitment(receipt,field='receipt_sha256',exclude=()):
    body={k:v for k,v in receipt.items()if k not in (field,*exclude)}
    require(receipt[field]==digest(body),f'{field} mismatch')
def check_scope_claims(r,batch=False):
    require(r['human_semantics_acquired']is False and r['world_commitment']is False,'world or human semantic truth overclaim')
    if batch:require(r['actual_a8_occupancy_attested_for_batch']is False,'finite signature falsely called actual observation')

def typed_operator(o):return {k:o[k]for k in ('id','evidence_id','table')}
def typed_point_candidate(c):return {'mask':c['mask'],'operator_id':c['operator_id']}
def typed_shape(s):return {k:s[k]for k in ('prefix0','suffix0','prefix1','suffix1','tail','swap')}
def typed_model(m):return {'shape':typed_shape(m['shape']),'q':m['q'],'t':m['t'],'source_raw_candidates':[typed_point_candidate(c)for c in m['source_raw_candidates']]}
def typed_alternative(a):return {'shape':typed_shape(a['shape']),'source_raw_candidates':[typed_point_candidate(c)for c in a['source_raw_candidates']],'accepted':a['accepted'],'conflicts':a['conflicts']}
def typed_extension(e):return {'model_index':e['model_index'],'model':typed_model(e['model']),'program':typed_point_candidate(e['program']),'acquired_role':e['acquired_role'],'acquired_phrase':e['acquired_phrase']}
def typed_hypothesis(x):return {'source_model_index':x['source_model_index'],'training_operator_id':x['training_operator_id'],'interval_phrase':x['interval_phrase'],'program':{'steps':x['program']['steps']}}
def typed_alias(a):return {k:a[k]for k in ('phrase','kind','identity','evidence_id','endpoints')}
def typed_binding(b):
    out={k:b[k]for k in ('before_class','between_class_place','tail','class_id','place_id','interval_id','endpoints')}
    out.update({k:typed_alias(b[k])for k in ('class_alias','place_alias','interval_alias')})
    return out
def typed_binding_inventory(x):
    return {'hits':[{'alias':typed_alias(y['alias']),'token_span':y['token_span'],'byte_span':y['byte_span']}for y in x['hits']],
            'bindings':[typed_binding(y)for y in x['bindings']],'refusal':x['refusal']}
def typed_scope(x):
    objects=[]
    for o in x['objects']:
        witnesses=[{k:w[k]for k in ('id','record_id','time','toward')}for w in o['witnesses']]
        c=o['coverage'];coverage=None if c is None else {k:c[k]for k in ('id','record_id','start','end','witness_ids')}
        objects.append({'object_id':o['object_id'],'member':o['member'],'witnesses':witnesses,'coverage':coverage})
    out={k:x[k]for k in ('scope_pin','class_id','place_id','interval_id','start','end')};out['objects']=objects;return out
# Rust ScenePin.projected is a serde Value, so all nested keys follow sorted map serialization.
def value(v):
    if isinstance(v,dict):return {k:value(v[k])for k in sorted(v)}
    if isinstance(v,list):return [value(x)for x in v]
    if isinstance(v,tuple):return [value(x)for x in v]
    return v
def typed_scene_pin(p):
    return {k:value(p[k])if k=='projected'else p[k] for k in ('ledger','world','revision','revision_digest','scene_digest','projected')}
def typed_request(r):
    return {'ledger':r['ledger'],'world':r['world'],'raw':r['raw'],'label':r['label'],'teacher':{k:r['teacher'][k]for k in ('id','payload','sha256')},'supersedes':r.get('supersedes')}
def typed_entry(e):
    return {'request':typed_request(e['request']),'scene':typed_scene_pin(e['scene']),
            'binding_inventory':typed_binding_inventory(e['binding_inventory']),'binding':typed_binding(e['binding']),'scope':typed_scope(e['scope']),
            'world_signature':e['world_signature'],'index':e['index'],'challenge':e['challenge'],'prior_learning_sha256':e['prior_learning_sha256']}
def typed_root(r):
    return {'source_id':r['source_pin']['id'],'source_pin':value(r['source_pin']),'models':[typed_model(m)for m in r['source_models']],
            'operators':[typed_operator(o)for o in r['operators']],'raw':r['raw'],'scene':typed_scene_pin(r['root_scene']),
            'binding_inventory':typed_binding_inventory(r['root_binding_inventory']),'binding':typed_binding(r['binding']),
            'scope':typed_scope(r['root_scope']),'initial_signature':r['initial_signature'],'hypotheses':[typed_hypothesis(x)for x in r['hypotheses']],
            'pool_sha256':r['training_pool_sha256']}

def verify_operator_inventory(inv):
    require(inv['complete_inventory_replayed']is True and not inv['human_semantics_acquired']and not inv['world_commitment'],'unverified or overclaimed procedure inventory')
    full=inv['full_inventory'];generation=inv['dependency_record_generation_sha256'];expected=digest([generation,full])
    require(len(generation)==64 and expected==inv['inventory_sha256'] and 0<len(full)<=32 and len({x['id']for x in full})==len(full),'complete proof inventory hash/identity/bounds')
    ops=[]
    for row in full:
        if row['applicable']:
            require(row['reason']=='finite_count_invariant' and row['full_domain_worlds']==340 and len(row['full_domain_sha256'])==64 and row['counterexample']is None,'operator lacks independent finite proof receipt')
            ops.append({'id':row['id'],'evidence_id':digest([expected,row]),'table':row['table']})
        elif row['reason']=='depends_on_more_than_restrictor_and_intersection_counts':
            c=row['counterexample'];require(c['first_domain_index']!=c['second_domain_index']and c['first_answer']!=c['second_answer'],'count-invariance exclusion missing witness')
        else:require(row['reason'] in ('not_current_active','not_boolean','not_current_valid'),'unaccounted excluded operator')
    require(ops==inv['operators'],'enumerated applicable raw IDs differ')
    op_tables(ops)
    return ops

def point_frames(frame):
    segments=[[]];kinds=[]
    for x in frame:
        if x['kind']=='hole':kinds.append(x['anchor']);segments.append([])
        else:require(x['kind']=='raw','point frame token variant');segments[-1].append(x['text'])
    require(kinds==['class','place'],'source point grammar unsupported')
    return {'before_class':segments[0],'between_class_place':segments[1],'tail':segments[2]}
def active_event_rows(history,root_raw,schema,judge,worlds):
    events=[]
    for i,e in enumerate(history):
        ind=e['index'];label=e['label']
        require(type(ind)is int and 0<=ind<len(worlds),'source history index outside frozen pool')
        require(e['raw']==root_raw and tuple(e['world_signature'])==worlds[ind],'source raw frame or ordered signature differs')
        if not e['challenge']:require(label==judge(root_raw,worlds[ind]),'source active teacher label differs')
        teacher={'schema':schema,'ledger':e['ledger'],'world':e['world'],'raw':e['raw'],'label':label,'scene_artifact_sha256':e['scene_digest']}
        require(e['teacher_sha256']==digest(teacher)and all(len(e[x])==64 for x in ('record_sha256','scene_digest','teacher_sha256','prior_learning_sha256')),'source teacher/record/scene commitments differ')
        events.append({'id':e['teacher_id'],'index':ind,'label':label,'supersedes':e['supersedes'],'challenge':e['challenge']})
    return events

def verify_a9x_pin(pin,ops,inventory):
    check_scope_claims(pin)
    require(pin['schema']=='idea-a9x-active-source-pin-v1'and pin['operators']==ops and pin['operator_sha256']==h([typed_operator(o)for o in ops]) and pin['operator_inventory_sha256']==inventory['inventory_sha256']and pin['dependency_record_generation_sha256']==inventory['dependency_record_generation_sha256'],'prior A9x operator proof pin changed')
    require(pin['training_pool_sha256']==digest(POINT_TRAIN)and pin['through_events']==len(pin['history']),'prior A9x pool/through-events differs')
    tables=op_tables(ops);cands=list(I.product(MASKS,sorted(tables)))
    audit=AttentionAudit(cands,POINT_TRAIN,lambda c:(point_prediction(c,w,tables)for w in POINT_TRAIN))
    events=active_event_rows(pin['history'],pin['raw'],'a9x-simulator-label-v1',point_teacher,POINT_TRAIN)
    prefix=[]
    for j,e in enumerate(events):
        state=audit.state(prefix);prior={'learning':{'alive':[{'mask':m,'operator_id':o}for m,o in state['alive']],'next':state['next'],'behavior_classes':state['behavior_classes'],'raw_candidates':state['raw_candidates'],'measured':state['measured']}}
        require(digest(prior)==pin['history'][j]['prior_learning_sha256'],'prior A9x exact prefix digest mismatch')
        prefix.append(e)
    final=audit.replay(events);alive=[{'mask':list(m),'operator_id':o}for m,o in final['alive']]
    require(final['eligible']and alive==pin['alive'],'prior A9x raw survivor inventory or active eligibility differs')
    return alive

def refactor_model_product(pins,ops):
    f=[point_frames(p['frame'])for p in pins];tables=op_tables(ops)
    require(len(pins)==3 and len({canonical(x['frame'])for x in pins})==3 and all(x['tail']==f[0]['tail']for x in f),'prior source frame/tail inventory mismatch')
    def cuts(regions):
        rs=regions[0];ok=[]
        for i,j in I.combinations(range(len(rs)+1),2):
            p,s=rs[:i],rs[j:]
            if all(phrase_at(r,p,s)is not None for r in regions):ok.append((p,s))
        return sorted(ok,key=lambda x:(len(x[0]),len(x[1])))
    alternatives=[];models=[]
    for (p0,s0),(p1,s1),swap in I.product(cuts([x['before_class']for x in f]),cuts([x['between_class_place']for x in f]),(False,True)):
        shape={'prefix0':p0,'suffix0':s0,'prefix1':p1,'suffix1':s1,'tail':f[0]['tail'],'swap':swap}
        for chosen in I.product(*(p['alive']for p in pins)):
            q={};t={};conflicts=[]
            for i,(frame,c)in enumerate(zip(f,chosen)):
                a,b=decode_model({'shape':shape},frame,allow_swap=True)
                m=tuple(c['mask']);o=c['operator_id']
                require(m in MASKS and o in tables,'source raw candidate stale')
                if a in q and q[a]!=o:conflicts.append(f'source_{i}_q_raw_identity_conflict')
                if b in t and t[b]!=m:conflicts.append(f'source_{i}_t_raw_mask_conflict')
                q.setdefault(a,o);t.setdefault(b,m)
            alternatives.append({'shape':shape,'source_raw_candidates':list(chosen),'accepted':not conflicts,'conflicts':conflicts})
            if not conflicts:models.append({'shape':shape,'q':[(list(k),v)for k,v in sorted(q.items())],'t':[(list(k),list(v))for k,v in sorted(t.items())],'source_raw_candidates':list(chosen)})
            require(len(alternatives)<=4096,'all raw prior candidate products cap')
    require(bool(models),'no consistent source factor model')
    return alternatives,models

def reconstruct_extension(models,frame,operators):
    tables=op_tables(operators);xs=[]
    for i,m in enumerate(models):
        q,t=model_maps(m,tables);a,b=decode_model(m,frame,allow_swap=True)
        require((a in q)!=(b in t),'extension must introduce exactly one new factor')
        if a not in q:
            for oid in sorted(tables):
                nm={**m,'q':[(list(k),v)for k,v in sorted((q|{a:oid}).items())]}
                xs.append({'model_index':i,'model':value(nm),'program':{'mask':list(t[b]),'operator_id':oid},'acquired_role':'q','acquired_phrase':list(a)})
        else:
            for mask in MASKS:
                nm={**m,'t':[(list(k),list(v))for k,v in sorted((t|{b:mask}).items())]}
                xs.append({'model_index':i,'model':value(nm),'program':{'mask':list(mask),'operator_id':q[a]},'acquired_role':'t','acquired_phrase':list(b)})
        require(len(xs)<=4096,'source extension product bound')
    return value(xs)

def verify_source_pin(pin,inventory,previous=None):
    """Independent A9y source replay. A prior actual A9y frozen status/activation
    receipt may be supplied for exact history/root scene commitment comparison.
    Compact pins cannot reconstruct omitted A8 records by themselves; this is
    an explicit prerequisite to the eventual full Store-level gate.
    """
    check_scope_claims(pin);ops=verify_operator_inventory(inventory);tables=op_tables(ops)
    require(pin['schema']=='idea-a9y-active-source-pin-v1'and ops==pin['operators'] and pin['operator_sha256']==h([typed_operator(o)for o in ops]) and pin['operator_inventory_sha256']==inventory['inventory_sha256']and pin['dependency_record_generation_sha256']==inventory['dependency_record_generation_sha256'],'source A9y current operator proof pins differ')
    pins=pin['source_pins'];require(len(pins)==3 and pin['source_pin_sha256']==digest(pins),'source A9x dependency pin inventory differs')
    prior=[verify_a9x_pin(p,ops,inventory)for p in pins]
    alt,models=refactor_model_product(pins,ops)
    require(h({'alternatives':[typed_alternative(a)for a in alt],'models':[typed_model(m)for m in models]})==pin['structural_inventory_sha256'],'exact source scaffold/raw product digest differs')
    ext=reconstruct_extension(models,point_frames(pin['frame']),ops)
    require(h([typed_extension(x)for x in ext])==pin['initial_extension_sha256'],'exact A9y raw extension inventory digest differs')
    by_id={canonical(x):x for x in ext}
    audit=AttentionAudit(list(by_id),POINT_TRAIN,lambda k:(point_prediction((tuple(by_id[k]['program']['mask']),by_id[k]['program']['operator_id']),w,tables)for w in POINT_TRAIN))
    events=active_event_rows(pin['history'],pin['raw'],'a9y-simulator-label-v1',point_teacher,POINT_TRAIN)
    prefix=[]
    for j,e in enumerate(events):
        state=audit.state(prefix);p={'learning':{'alive':[by_id[k]for k in state['alive']],'next':state['next'],'behavior_classes':state['behavior_classes'],'raw_candidates':state['raw_candidates'],'measured':state['measured']}}
        require(digest(p)==pin['history'][j]['prior_learning_sha256'],'exact source A9y prefix learning commitment differs')
        prefix.append(e)
    final=audit.replay(events);alive=[by_id[k]for k in final['alive']]
    require(final['eligible'] and alive==pin['alive'] and [x['model']for x in alive]==pin['models'] and pin['through_events']==len(events),'actual current A9y source survivor inventory differs')
    if previous is not None:
        require(previous['activation']['history_sha256']==pin['history_sha256'] and previous['activation']['root_sha256']==pin['root_sha256'] and previous['activation']['version']==pin['activation_version'] and previous['activation']['through_events']==pin['through_events']and previous['learning']['alive']==pin['alive'] and previous['source_pins']==pin['source_pins'] and previous['root_scene']['scene_digest']==pin['root_scene_digest'],'prior independently audited A9y activation changed')
    return {'operators':ops,'models':pin['models'],'prior_source_raw_survivors':prior,'source_structural_alternatives':len(alt),'source_raw_extensions':len(ext),'source_survivors':len(alive),'exact_compact_source_replay':True,'previous_full_A9y_receipt_compared':previous is not None}

def scene_pin(scene):
    return {'ledger':scene['ledger'],'world':scene['manifest']['world'],'revision':scene['revision'],'revision_digest':scene['revision_digest'],'scene_digest':scene['scene_digest'],'projected':scene}
def scene_from_pin(p,ledger_views,artifacts):
    """Actual historical projection; arguments are independently extracted
    from accepted A8 evidence logs/immutable artifact records, not pin data."""
    led=p['ledger'];at=p['revision']
    s=project(led,p['world'],ledger_views[led],artifacts[led],at)
    require(p==scene_pin(s),'exact historical scene pin differs from actual A8 evidence')
    return s

def verify_raw_teacher(req,scene):
    t=req['teacher'];payload=t['payload']
    require(len(payload.encode())<=16384 and hashlib.sha256(payload.encode()).hexdigest()==t['sha256'],'teacher byte/hash mismatch')
    import json
    want={'schema':'a9z-simulator-label-v1','ledger':req['ledger'],'world':req['world'],'raw':req['raw'],'label':req['label'],'scene_artifact_sha256':scene['scene_digest']}
    require(json.loads(payload)==want,'teacher detached from exact scene/raw label locator')
def check_scene_binding(raw,scene,inventory,frame=None):
    aliases=grounded_aliases(scene);expected=alias_inventory(raw,aliases)
    require(expected==inventory,'complete interval alias hits/covers/refusal differ')
    if frame is not None:require(expected['refusal']is None and expected['bindings']==[frame],'authoritative unique grounded frame differs')
    return expected

def verify_status(status,inventory,ledger_views,artifacts,prior_a9y=None,old_root=None,allow_stale=False):
    """Audit actual Store root and every history prefix against independent A8
    projection. The caller must pass observed current ledger views (not copied
    from the status), including all referenced immutable artifacts. Re-run
    verify_status after actual correction; stale or conflicting state cannot
    confer active authority.
    """
    check_scope_claims(status)
    p=status['source_pin'];source=verify_source_pin(p,inventory,prior_a9y)
    ops=source['operators'];models=source['models']
    require(status['operators']==ops and status['source_models']==models and status['training_pool_size']==len(TRAIN) and status['training_pool_sha256']==digest(TRAIN),'actual interval root dependencies/pool mismatch')
    if old_root is not None:
        for k in ('source_pin','operators','source_models','hypotheses','root_sha256','root_binding_inventory','root_scene','root_scope','binding','initial_signature','training_pool_sha256'):
            require(status[k]==old_root[k],'immutable interval root component changed')
    scene=scene_from_pin(status['root_scene'],ledger_views,artifacts)
    check_scene_binding(status['raw'],scene,status['root_binding_inventory'],status['binding'])
    scope=verified_scope(scene,status['binding']);sig=complete_signature(scene,status['binding'],4)
    require(scope==status['root_scope']and list(sig)==status['initial_signature']and sig in TRAIN,'root complete scope/signature commitment mismatch')
    hyps=actual_hypotheses(models,status['binding'],ops)
    require([hypothesis_wire(x)for x in hyps]==status['hypotheses'],'complete raw interval hypotheses differ')
    require(h(typed_root(status))==status['root_sha256'],'typed immutable interval root digest differs')
    audit=interval_attention(hyps,ops);events=[];previous=[]
    for i,e in enumerate(status['events']):
        req=e['request'];s=scene_from_pin(e['scene'],ledger_views,artifacts)
        require(req['ledger']==s['ledger']and req['world']==s['manifest']['world']and req['raw']==status['raw'],'actual teaching scene locator/raw differs')
        verify_raw_teacher(req,s);check_scene_binding(req['raw'],s,e['binding_inventory'],e['binding'])
        require(all(e['binding'][k]==status['binding'][k] for k in ('before_class','between_class_place','tail')),'teaching frame residual changed')
        sig=complete_signature(s,e['binding'],4)
        require(e['scope']==verified_scope(s,e['binding'])and tuple(e['world_signature'])==sig and TRAIN[e['index']]==sig,'actual complete teaching signature/scope differs')
        if not e['challenge']:require(req['label']==teacher(req['raw'],sig,4,*e['binding']['endpoints']),'actual simulator teacher label differs')
        try:
            state=audit.state(events);state['alive']=[hypothesis_wire(x)for x in state['alive']];prior={'learning':state}
        except InvalidEvidence as err:
            reason='A9z conflicting active evidence labels'if 'conflicting' in str(err)else'A9z all raw hypotheses contradicted'
            prior={'refusal':reason}
        require(digest(prior)==e['prior_learning_sha256'],'exact prior-learning commitment differs')
        events.append({'id':req['teacher']['id'],'index':e['index'],'label':req['label'],'supersedes':req.get('supersedes'),'challenge':e['challenge']})
        previous.append(e)
    require(status['history_sha256']==h([typed_entry(e)for e in previous])and status['event_count']==len(events),'exact typed ordered event history digest/count differs')
    inactive={e.get('supersedes')for e in events}
    active=[e for e in events if e['id']not in inactive]
    require(status['active_measurements']==len(active),'active teacher count mismatch')
    # Every active source scene must still match its current ledger.
    stale=False
    ps=[status['root_scene']]+[e['scene']for e in status['events']if e['request']['teacher']['id']not in inactive]
    for pin_scene in ps:
        led=pin_scene['ledger']
        try:curr=project(led,pin_scene['world'],ledger_views[led],artifacts[led])
        except InvalidEvidence:stale=True;continue
        stale |= scene_pin(curr)!=pin_scene
    conflict=False
    try:
        final=audit.replay(events);final['alive']=[hypothesis_wire(x)for x in final['alive']]
    except InvalidEvidence as e:
        require(str(e)in ('conflicting active teacher evidence','every raw model contradicted'),'history replay invalid: '+str(e))
        conflict=True;final=None
    require(status['learning']==final,'actual learner state differs from independent complete replay')
    if not stale and not conflict:
        require(status['next_world']==(list(TRAIN[final['next']])if final['next']is not None else None),'next experiment signature differs')
    a=status['activation']
    if a is not None:
        require(not stale and not conflict and final['eligible']and a['learning']==final and a['through_events']==len(events)and a['root_sha256']==status['root_sha256']and a['history_sha256']==status['history_sha256']and a['operator_sha256']==h([typed_operator(o)for o in ops]),'stale or ineligible activation receipt')
        require(status['status']=='active_conditional_behavior','active status mismatch')
    else:
        if stale:require(status['status']=='stale_grounded_evidence','stale scene retained authority')
        elif conflict:require(status['status']=='contradictory_or_no_surviving_program','teacher conflict retained authority')
        elif final['eligible']:require(status['status']=='eligible_for_activation','eligible but inactive status changed')
        else:require(status['status']=='inquiry','unresolved inquiry status changed')
    require(allow_stale or not stale,'expected live interval Store root')
    return {'source':source,'hypotheses':hyps,'events':events,'active':a is not None,'stale':stale,'conflict':conflict,'alive':[hypothesis_key(x)for x in final['alive']]if final else []}

def verify_query(receipt,scene,activated_status):
    """Check all actual per-binding/model alternatives, exact supporting
    witness set, possible-count range and consensus. Assumes caller has used
    verify_status and a fresh actual scene projection (not receipt copies).
    """
    check_scope_claims(receipt);verify_commitment(receipt)
    require(activated_status['activation']is not None,'no independently audited active interval policy')
    a=activated_status['activation'];models=activated_status['source_models'];alive=[hypothesis_key(x)for x in a['learning']['alive']];ops=activated_status['operators']
    require(receipt['source_models']==models and receipt['alive_hypotheses']==a['learning']['alive']and receipt['source_pin_sha256']==digest(activated_status['source_pin']) and receipt['root_sha256']==a['root_sha256'] and receipt['history_sha256']==a['history_sha256'] and receipt['operator_sha256']==a['operator_sha256']and receipt['activation_version']==a['version'],'query source/operator/activation commitment changed')
    require(receipt['scene']==scene_pin(scene)and receipt['scene_digest']==scene['scene_digest']and receipt['scene_revision']==scene['revision']and receipt['scene_revision_digest']==scene['revision_digest'],'query actual evidence projection pin mismatch')
    require(receipt['complete_all_member_logs_claimed']is False,'aggregate completion overclaimed all log completeness')
    inv=check_scene_binding(receipt['raw'],scene,receipt['binding_inventory'])
    grounds=[]
    for i,b in enumerate(inv['bindings']):
        ii=interpretations(models,alive,b,ops)
        try:
            scope=verified_scope(scene,b);evaluation=scope_evaluation(scene,scope['scope_pin'],models,alive,b,ops);refusal=None
        except InvalidEvidence as e:
            scope=None;evaluation=None
            # The only invalid projected scope in a validated scene is empty
            # restrictor (unknown class/place/interval ruled out by aliases).
            require(str(e)=='empty restrictor','unexpected independent projected scope refusal')
            refusal='empty restrictor outside pilot'
        grounds.append({'binding_index':i,'scope':scope,'interpretation_inventory':ii,'evaluation':evaluation,'refusal':refusal})
    require(receipt['groundings']==grounds,'complete query grounding/witness/model alternatives differ')
    strict=inv['refusal']is None and len(grounds)==1
    answer=grounds[0]['evaluation']['answer']if strict and grounds[0]['evaluation']is not None else None
    status='conditional_executable_answer'if answer is not None else'abstain_unresolved_alias_cover'if not strict else'abstain_incomplete_or_disagreeing_interval_evidence'
    require(receipt['answer']is answer and receipt['status']==status,'query tri-state consensus/status differs')
    return answer

@lru_cache(maxsize=1)
def heldout_pool_digest():
    hh=hashlib.sha256();hh.update(b'[')
    for i,w in enumerate(pool(5,(4,))):
        if i:hh.update(b',')
        hh.update(canonical(w))
    hh.update(b']');require(i+1==714120,'frozen heldout pool count')
    return hh.hexdigest()
class StreamAudit:
    """Independent streamed whole-denominator checker. No answer caching or
    skipping duplicate raw interpretations. Accepts exact successful request
    chunks and receipts; failed attempts must be logged separately, never
    advance audit offset.
    """
    def __init__(self,manifest,actual_alias_scene,activated_status):
        verify_commitment(manifest,'manifest_sha256',('stream_id',));check_scope_claims(manifest,True)
        require(manifest['stream_id']==manifest['manifest_sha256']and manifest['schema']=='idea-a9z-finite-stream-manifest-v1'and manifest['status']=='pinned_read_only_finite_stream','stream identity/schema/status mismatch')
        require(manifest['length']==5 and manifest['denominator']==714120 and manifest['max_chunk']==4096 and manifest['pool_sha256']==heldout_pool_digest()and tuple(manifest['endpoints'])in WINDOWS and manifest['raw']in HOLD,'stream frozen denominator/window/bounds differ')
        require(manifest['alias_scene']==scene_pin(actual_alias_scene),'stream alias scene pin is not actual evidence')
        a=activated_status['activation'];require(a is not None,'stream requires active audited policy')
        self.ops=activated_status['operators'];self.models=activated_status['source_models'];self.alive=[hypothesis_key(x)for x in a['learning']['alive']]
        require(manifest['source_pin']==activated_status['source_pin']and manifest['source_pin_sha256']==digest(manifest['source_pin'])and manifest['operators']==self.ops and manifest['source_models']==self.models and manifest['alive_hypotheses']==a['learning']['alive'] and manifest['root_sha256']==a['root_sha256']and manifest['history_sha256']==a['history_sha256']and manifest['operator_sha256']==a['operator_sha256']and manifest['activation_version']==a['version'],'stream source/operator/activation pin mismatch')
        inv=check_scene_binding(manifest['raw'],actual_alias_scene,manifest['binding_inventory'])
        require(inv['refusal']is None,'stream alias coverage incomplete')
        self.frame=inv['bindings'][0];require(self.frame['endpoints']==manifest['endpoints'],'stream bound alias endpoints differ')
        self.expected=interpretations(self.models,self.alive,self.frame,self.ops)
        require(manifest['interpretation_inventory']==self.expected,'stream dropped raw model interpretations')
        self.m=manifest;self.pool=iter(pool(5,(4,)));self.offset=0;self.chunks=0
        self.chain=digest(['a9z-stream-chain-v1',manifest['manifest_sha256']]);self.rows_hash=hashlib.sha256();self.answered=0;self.correct=0;self.positive=0
        self.fixed={True:[],False:[]}
    def chunk(self,requested_offset,worlds,receipt):
        verify_commitment(receipt);verify_commitment(receipt,'chunk_body_sha256',('chain_sha256','receipt_sha256'));check_scope_claims(receipt,True)
        require(receipt['schema']=='idea-a9z-finite-stream-chunk-v1'and receipt['status']=='conditional_finite_signature_evaluation' and receipt['stream_id']==self.m['stream_id']and receipt['manifest_sha256']==self.m['manifest_sha256']and requested_offset==self.offset==receipt['offset']and 1<=len(worlds)<=4096 and receipt['count']==len(worlds)and receipt['next_offset']==self.offset+len(worlds)<=714120 and receipt['worlds_sha256']==digest(worlds)and receipt['previous_chain_sha256']==self.chain,'stream chunk exact request/offset/bound/hash mismatch')
        expected=signature_batch(self.models,self.alive,self.frame,self.ops,5,worlds)
        require(receipt['answers']==expected['answers'] and receipt['interpretation_inventory']==expected['interpretation_inventory']==self.expected,'stream exact independent candidate prediction differs')
        for w,z in zip(worlds,receipt['answers']):
            require(tuple(w)==next(self.pool,None),'stream world order/coverage differs')
            y=teacher(self.m['raw'],w,5,*self.m['endpoints'])
            self.rows_hash.update(row_bytes(w,y,z));self.answered+=z is not None;self.correct+=z is y;self.positive+=y
            ids=self.fixed[y]
            if len(ids)<2:ids.append(self.offset)
            else:ids[1]=self.offset
            self.offset+=1
        self.chain=digest([self.chain,requested_offset,len(worlds),receipt['worlds_sha256'],receipt['chunk_body_sha256']])
        require(receipt['chain_sha256']==self.chain,'stream rolling evidence chain mismatch')
        self.chunks+=1
    def close(self,receipt):
        verify_commitment(receipt);check_scope_claims(receipt,True)
        require(receipt['schema']=='idea-a9z-finite-stream-close-v1'and receipt['status']=='complete_fixed_signature_stream'and receipt['stream_id']==self.m['stream_id']and receipt['manifest_sha256']==self.m['manifest_sha256']and receipt['denominator']==receipt['verified_offsets']==self.offset==714120 and next(self.pool,None)is None and receipt['chunk_count']==self.chunks and receipt['pool_sha256']==self.m['pool_sha256']and receipt['final_chain_sha256']==self.chain,'stream exact close denominator/chain mismatch')
        return {'raw':self.m['raw'],'interval':self.m['endpoints'],'denominator':self.offset,'answered':self.answered,'correct':self.correct,'positive':self.positive,'negative':self.offset-self.positive,'digest':self.rows_hash.hexdigest(),'sample_indices':{str(k):v for k,v in self.fixed.items()},'actual_stream_chunks':self.chunks}

def verify_fixed_observations(records,activated_status,expected_heldout,ledger_views,artifacts):
    """24 actual A8 observations from the frozen teacher-only design; no
    replacement by successful predictions. Each record contains raw/window,
    index, ledger/world, exact apply, exact cold_apply, exact verify receipt.
    """
    expected={(tuple(r['interval']),r['raw'],i):y for r in expected_heldout for y in (False,True)for i in r['sample_indices'][str(y)]}
    require(len(expected)==24 and len(records)==24,'fixed actual observations exact denominator')
    wanted={k[2]for k in expected};signatures={i:w for i,w in enumerate(pool(5,(4,)))if i in wanted}
    seen=set();out=[]
    for x in records:
        key=tuple(x['window']),x['raw'],x['index']
        require(key in expected and key not in seen,'unexpected or duplicate actual heldout scene')
        seen.add(key);r=x['apply'];scene=project(x['ledger'],x['world'],ledger_views[x['ledger']],artifacts[x['ledger']])
        require(x['cold_apply']==r and x['verify']['receipt_sha256']==r['receipt_sha256'] and x['verify']['answer']==r['answer'] and x['verify']['status']=='verified_exact_current_interval_receipt','actual heldout cold replay/verify differs')
        frame=alias_inventory(x['raw'],grounded_aliases(scene))['bindings']
        require(len(frame)==1 and frame[0]['endpoints']==x['window'],'fixed observed raw scope differs')
        sig=complete_signature(scene,frame[0],5,whole_coverage=False)
        require(sig==signatures[x['index']],'actual observed scene does not match frozen signature index')
        objects=scope_views(scene,frame[0]['class_id'],frame[0]['place_id'],frame[0]['interval_id'])
        require(all(o['coverage']is not None for o in objects),'fixed actual heldout did not have complete log coverage for every object')
        truth=teacher(x['raw'],sig,5,*x['window'])
        require(truth==expected[key],'actual fixed teacher polarity differs')
        answer=verify_query(r,scene,activated_status)
        out.append({'window':x['window'],'raw':x['raw'],'index':x['index'],'teacher':truth,'answer':answer,'receipt_sha256':r['receipt_sha256']})
    require(seen==set(expected),'fixed actual heldout scene missing')
    return out

def verify_stream_gate(closed_reports,frozen_heldout):
    """Report exact current finite accuracy and coverage, not unconditional
    success. All six complete closed streams must remain in frozen order.
    """
    require(len(closed_reports)==len(frozen_heldout)==6,'six full closed streams required')
    for actual,frozen in zip(closed_reports,frozen_heldout):
        for k in ('raw','interval','denominator','positive','negative','sample_indices'):
            require(actual[k]==frozen[k],'closed group changed prospective teacher denominator/index')
        require(0<=actual['correct']<=actual['answered']<=actual['denominator'],'invalid exact answer coverage/count')
    total=sum(x['denominator']for x in closed_reports);answered=sum(x['answered']for x in closed_reports);correct=sum(x['correct']for x in closed_reports)
    require(total==4284720,'finite gate full denominator missing')
    return {'total':total,'answered':answered,'correct':correct,'wrong_answered':answered-correct,
            'exact_all_outcomes':all(a['digest']==f['digest']for a,f in zip(closed_reports,frozen_heldout)),
            'authored_fixed_regression_gate_pass':total==answered==correct,
            'actual_A8_occupancy_attested_for_batch':False,'independent_human_test':False}
