#!/usr/bin/env python3
"""Independent A9k evaluator. Never trains or changes the application.
No test generator; a separate custodian must supply postfreeze cases.
"""
import argparse, collections, hashlib, json, os, pathlib, random, re, selectors, shutil, statistics, subprocess, tempfile, time
P=pathlib.Path
SCHEMA='a9k-independent-witness-cases-v1'
EXCLUDED=set('who what which where when why how do does did is are was were the a an to of in on by'.split())
STRATA=('ordinary','late','decoy','no_witness','identity_resource')
ARMS=('document','lexical','learned')
KS=(4,8,16,32)
FALSE_FLAGS='world_commitment asserted_world_fact raw_text_persisted globally_verified complete_answer_verified cross_window_identity_resolved cross_window_inference closed_world'.split()
def need(condition,message):
    if not condition: raise ValueError(message)
def canon(obj): return json.dumps(obj,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def sha(data): return hashlib.sha256(data).hexdigest()
def textsha(text): return sha(text.encode())
def load(p): return json.loads(P(p).read_text())
def filehash(p): return sha(P(p).read_bytes())
def atomic(p,obj):
    p=P(p);p.parent.mkdir(parents=True,exist_ok=True)
    t=p.with_name(p.name+'.tmp'); data=canon(obj)+b'\n'
    with t.open('xb') as f: f.write(data);f.flush();os.fsync(f.fileno())
    os.replace(t,p); fd=os.open(p.parent,os.O_DIRECTORY);os.fsync(fd);os.close(fd)
def snapshot(db):
    return {str(p.relative_to(db)):filehash(p) for p in sorted(db.rglob('*')) if p.is_file() and p.suffix!='.lock' and p.name!='LOCK'}
def utf_tokens(s):
    # Python per-codepoint lower, not whole-string casefold (Rust char lowercase).
    out=[];run=''
    for c in s:
        if c.isalnum(): run+=c.lower()
        elif run: out.append(run);run=''
    if run:out.append(run)
    return out

def plan(passage):
    data=passage.encode(); spans=[]; cursor=0; start=None
    # Only newline is delimiter; Python splitlines also recognizes other characters.
    for line in re.findall(rb'[^\n]*\n|[^\n]+$',data):
        if not line.decode().strip():
            if start is not None: spans.append((start,cursor));start=None
        elif start is None:start=cursor
        cursor+=len(line)
    if start is not None:spans.append((start,len(data)))
    need(len(spans)<=512,'document outside block cap')
    wins=[];withheld=[];cur=None;s=textsha(passage)
    def finish():
        nonlocal cur
        if cur is not None:
            index=len(wins);a,b=cur['original_range'];cur['window_index']=index;cur['window_id']=f'a9-window-{s}-{index}-{a}-{b}';wins.append(cur);cur=None
    for i,(a,b) in enumerate(spans):
        dots=data[a:b].count(b'.')
        reason='whole_block_byte_budget' if b-a>16384 else 'whole_block_period_budget' if dots>32 else None
        if reason:finish();withheld.append({'block_index':i,'original_range':(a,b),'raw_periods':dots,'reason':reason});continue
        if cur and b-cur['original_range'][0]<=16384 and cur['raw_periods']+dots<=32:
            cur['original_range']=(cur['original_range'][0],b);cur['raw_periods']+=dots;cur['block_indices'].append(i)
        else:finish();cur={'original_range':(a,b),'raw_periods':dots,'block_indices':[i]}
    finish();return wins,withheld

def rg(s):return (s['start_byte'],s['end_byte'])
def exactspan(data,s,offset=0):
    a,b=rg(s);need(type(a) is int and type(b) is int and 0<=a<b<=len(data),'span range invalid')
    need(data[a:b].decode()==s['text'],'span text mismatch')
    return {'start_byte':a+offset,'end_byte':b+offset,'text':s['text']}
def local_projection(passage,question,w,local):
    a,b=w['original_range'];data=passage.encode()[a:b];ident=w['window_id']
    need(local['schema']=='idea-a9-evidence-reader-v1' and local['source_sha256']==sha(data) and local['question_sha256']==textsha(question),'direct receipt digest/schema')
    for key in ('world_commitment','asserted_world_fact','raw_text_persisted','complete_answer_verified'):need(local[key] is False,'local world flag')
    need(local['unknown_means_no_proved_answer_not_false'] is True,'local unknown semantics')
    pos=local['verified_answers'];alts=local['conditional_alternatives']
    need(bool(pos)==(local['status']=='supported_by_passage_candidates'),'positive status')
    need(not pos or not alts,'conditional promotion')
    for alt in alts:
        need(alt['identity_confirmed'] is False and alt['conditional_not_answer'] is True,'conditional promotion')
    if not pos:return []
    src='a9-reader-'+sha(data); snap=local['source_snapshot_sha256']
    need(local['source_id']==src and re.fullmatch('[a-fA-F0-9]{64}',snap),'bad local namespace')
    flat=[]
    for e in local['executions']:
        pr=e['proof_verification'];ans=e['original_coordinate_answers'];exe=e['joined_coordinate_execution']
        need(pr['source_snapshot_sha256']==snap and pr['verified_positive_witnesses']==len(ans),'proof receipt/count')
        need(all(pr[z] is False for z in ('completeness_verified','world_truth_verified','abstention_verified_as_correct')) and exe['world_commitment'] is False,'local proof scope')
        need(bool(ans)==(exe['status']=='supported_by_passage'),'execution status');flat+=ans
    need(flat==pos,'root not exact projection')
    role=local['question_compiler']['wh_role'];need(role in ('agent','theme','recipient'),'wh role')
    def idok(i,k):return re.fullmatch(re.escape('discourse:'+src+':'+k+':')+r'[0-9]+',i) is not None
    def remap(s):return exactspan(data,s,a)
    out=[]
    for i,c in enumerate(pos):
        ent=c['entity'];need(idok(ent,'entity'),'local entity namespace');aw=[remap(x) for x in c['answer_spans']];ws=[];selected=[]
        for v in c['witnesses']:
            need(idok(v['claim_id'],'claim'),'local claim namespace')
            whole,pred=remap(v['whole']),remap(v['predicate_span']);need(rg(whole)[0]<=rg(pred)[0]<rg(pred)[1]<=rg(whole)[1],'predicate outside witness')
            roles={}
            for k,rv in v['roles'].items():
                need(k in ('agent','theme','recipient') and idok(rv['entity'],'entity'),'role invalid')
                m=remap(rv['mention']);need(rg(whole)[0]<=rg(m)[0]<rg(m)[1]<=rg(whole)[1],'mention outside witness')
                roles[k]={'local_entity_key':rv['entity'],'mention':m,'grounds':[remap(s) for s in rv['grounds']]}
                if k==role and rv['entity']==ent:selected.append(m)
            ws.append({'local_claim_id':v['claim_id'],'predicate':v['predicate'],'whole':whole,'predicate_span':pred,'roles':roles})
        need(ws and aw and selected==aw,'selected not witness projection')
        out.append({'window_id':ident,'local_candidate_index':i,'local_entity_key':ent,'answer_spans':aw,'witnesses':ws,'window_local_candidate':True,'globally_verified':False,'complete_answer_verified':False,'world_commitment':False})
    return out

def ceiling_eligible(case,w,local,candidates):
    # Per-window production caps, separate from multi-window aggregate caps.
    a,b=w['original_range'];data=case['passage'].encode()[a:b]
    if len(canon(local))>512*1024 or len(candidates)>256 or sum(len(c['witnesses']) for c in candidates)>512:return False
    admitted=[exactspan(data,x['original_span'],a) for x in local.get('admitted_fragments',[])]
    rejected=[{'reason':x['reason'],'original_span':exactspan(data,x['original_span'],a)} for x in local.get('rejected_blocks',[])]
    unresolved=local['status']!='supported_by_passage_candidates' or bool(rejected) or any(x['joined_coordinate_execution']['status']!='supported_by_passage' for x in local.get('executions',[]))
    row={'window_id':w['window_id'],'window_index':w['window_index'],'original_range':{'start_byte':a,'end_byte':b},'block_indices':w['block_indices'],'raw_periods':w['raw_periods'],'status':local['status'],'unresolved':unresolved,'local_candidate_count':len(candidates),'complete_answer_verified':False,'original_admitted_fragment_spans':admitted,'original_rejected_block_spans':rejected,'local_receipt_sha256':sha(canon(local)),'local_receipt_coordinate_system':'local reader original spans are window-relative; joined execution is local internal coordinates','local_receipt':local}
    return len(canon(row))+len(canon(candidates))<=512*1024
def witness_key(wid, answer, witness,role):
    # Exact original bytes and predicate/role; every annotated support role must match too.
    return canon({'window_id':wid,'answer':rg(answer),'whole':rg(witness['whole']),'predicate_span':rg(witness['predicate_span']),'predicate':witness['predicate'],'answer_role':role,'roles':{k:rg(v['mention']) for k,v in witness['roles'].items()}}).decode()
def gold_keys(case,wins):
    out=set();data=case['passage'].encode()
    for g in case['gold']:
        for span in [g['answer'],g['whole'],g['predicate_span'],*g['roles'].values()]:exactspan(data,span)
        need(g['answer_role'] in g['roles'] and g['answer']==g['roles'][g['answer_role']],'annotation wh role')
        a,b=rg(g['whole']);match=[w for w in wins if w['original_range'][0]<=a<b<=w['original_range'][1]]
        # Withheld/cross-window gold retained in all-gold denominator using explicit nonwindow identity.
        wid=match[0]['window_id'] if len(match)==1 else f'outside-window:{a}:{b}'
        key=witness_key(wid,g['answer'],{**g,'roles':{k:{'mention':v} for k,v in g['roles'].items()}},g['answer_role'])
        need(key not in out,'duplicate gold annotation');out.add(key)
    return out

def proposal_keys(candidates,locals_by_id):
    keys=set();bad=0;count=0
    for c in candidates:
        role=locals_by_id[c['window_id']]['question_compiler']['wh_role']
        for w in c['witnesses']:
            count+=1
            r=w['roles'].get(role)
            need(r is not None and r['local_entity_key']==c['local_entity_key'] and r['mention'] in c['answer_spans'],'invalid selected role')
            keys.add(witness_key(c['window_id'],r['mention'],w,role))
    return keys,count

def baseline_order(wins,case,arm):
    ids=list(range(len(wins)))
    if arm=='document':return ids
    q=set(utf_tokens(case['question']))-EXCLUDED;data=case['passage'].encode()
    return sorted(ids,key=lambda i:(-len(q&set(utf_tokens(data[slice(*wins[i]['original_range'])].decode()))),i))

class RPC:
    def __init__(self,bin,db,timeout=120):
        self.p=subprocess.Popen([str(P(bin).resolve()),str(db),'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,bufsize=0);self.timeout=timeout;self.buf=b''
    def call(self,op,**kwargs):
        start=time.monotonic();self.p.stdin.write(canon(dict(op=op,**kwargs))+b'\n');self.p.stdin.flush()
        with selectors.DefaultSelector() as sel:
            sel.register(self.p.stdout,selectors.EVENT_READ)
            while b'\n' not in self.buf:
                left=self.timeout-(time.monotonic()-start)
                need(left>0 and sel.select(left),'terminal rpc timeout')
                part=os.read(self.p.stdout.fileno(),65536);need(part,'terminal rpc EOF');self.buf+=part;need(len(self.buf)<=8*1024*1024,'terminal response cap')
        line,self.buf=self.buf.split(b'\n',1);v=json.loads(line);need(v.get('ok') is True,'terminal rpc refusal: '+str(v.get('error')));return v['result'],time.monotonic()-start,len(line)
    def close(self):
        self.p.stdin.close()
        try: need(self.p.wait(timeout=10)==0,'protocol nonzero exit')
        except subprocess.TimeoutExpired:self.p.kill();self.p.wait();raise
    def __enter__(self):return self
    def __exit__(self,typ,val,tb):
        if typ:self.p.kill();self.p.wait()
        else:self.close()

def check_plan(rows,expected,withheld):
    need(len(rows['windows'])==len(expected),'window plan count')
    for r,w in zip(rows['windows'],expected):
        need((r['window_id'],r['window_index'],rg(r['original_range']),r['raw_periods'],r['block_indices'])==(w['window_id'],w['window_index'],w['original_range'],w['raw_periods'],w['block_indices']),'plan/identity changed')
    if 'withheld_blocks' in rows:
        got=[dict(block_index=x['block_index'],original_range=rg(x['original_range']),raw_periods=x['raw_periods'],reason=x['reason']) for x in rows['withheld_blocks']];need(got==withheld,'withheld barrier changed')

def features(case,w):
    q=case['question'];words=utf_tokens(q);qwords=list(dict.fromkeys(x for x in words if x not in EXCLUDED));qset=set(qwords)
    t=case['passage'].encode()[slice(*w['original_range'])].decode();ts=utf_tokens(t);matches=list(dict.fromkeys(x for x in ts if x in qset));indices=[qwords.index(x) for x in matches]
    order='unavailable' if len(indices)<2 else 'aligned' if indices==sorted(indices) else 'reversed' if indices==sorted(indices,reverse=True) else 'mixed'
    fr='all' if qset and any(qset<=set(utf_tokens(f)) for f in t.split('.')) else 'some' if matches else 'none'
    dots=w['raw_periods'];n=len(t.encode());lead=words[0] if words and words[0] in ('who','what','which','where','when') else 'other'
    b={'leading':lead,'auxiliary':bool(set(words)&set('do does did is are was were has have had can could will would'.split())),'overlap_band':min(len(matches),3),'fragment':fr,'shared_order':order,'negative_marker':bool(set(ts)&{'not','never','no'}),'report_marker':bool(set(ts)&{'said','told','reported','planned'}),'byte_band':0 if n<=256 else 1 if n<=2048 else 2,'period_band':0 if dots==0 else 1 if dots==1 else 2 if dots<=8 else 3}
    return {'bucket':b,'distinct_content_overlap':len(matches)}
BUCKET_FIELDS='leading auxiliary overlap_band fragment shared_order negative_marker report_marker byte_band period_band'.split()
OBS_FIELDS='source_sha256 question_sha256 document_id_sha256 template_family_sha256 window_id_sha256 window_index bucket annotation_sha256 local_receipt_sha256 measurement_sha256 label actual_positive_candidates matched_witnesses wrong_witnesses'.split()
CELL_FIELDS='bucket useful not_useful unknown resolved_documents resolved_template_families priority'.split()
def typed_rows_hash(rows,fields):
    # Rust sha<T: Serialize> hashes struct declaration order, while the
    # observation seal hashes serde_json::Value (sorted keys) separately.
    def ordered(row):return {k:({f:row[k][f] for f in BUCKET_FIELDS} if k=='bucket' else row[k]) for k in fields}
    return sha(json.dumps([ordered(r) for r in rows],ensure_ascii=False,separators=(',',':'),allow_nan=False).encode())
def replay_table(policy):
    obs=policy['observations'];need(0<len(obs)<=120,'observation bound');need(policy['observations_sha256']==typed_rows_hash(obs,OBS_FIELDS) and policy['table_sha256']==typed_rows_hash(policy['table'],CELL_FIELDS),'policy aggregate seal');groups=collections.defaultdict(list);unique=set();docs={};fams={}
    for o in obs:
        body={k:v for k,v in o.items() if k!='measurement_sha256'};need(sha(canon(body))==o['measurement_sha256'],'observation receipt seal')
        need(o['label'] in ('useful','not_useful','unknown'),'invalid observation label');need(all(re.fullmatch('[a-fA-F0-9]{64}',o[k]) for k in ('source_sha256','question_sha256','document_id_sha256','template_family_sha256','window_id_sha256','annotation_sha256')),'malformed observation digest');
        if o['label']=='useful':need(o['matched_witnesses']>0 and o['actual_positive_candidates']>0 and o['local_receipt_sha256'] is not None,'invalid positive measurement')
        if o['label']=='not_useful':need(o['matched_witnesses']==0 and o['actual_positive_candidates']>0 and o['wrong_witnesses']>0 and o['local_receipt_sha256'] is not None,'invalid negative measurement')
        key=(o['source_sha256'],o['question_sha256'],o['window_index']);need(key not in unique,'duplicate measurement');unique.add(key)
        need(docs.setdefault(o['document_id_sha256'],o['source_sha256'])==o['source_sha256'] and fams.setdefault(o['source_sha256'],o['template_family_sha256'])==o['template_family_sha256'],'conflicting document identity')
        groups[canon(o['bucket'])].append(o)
    need(len(groups)<=128,'bucket bound');result={}
    for k,os in groups.items():
        counts=collections.Counter(o['label'] for o in os);u,n=counts['useful'],counts['not_useful'];resolved=[o for o in os if o['label']!='unknown'];d=len({o['source_sha256'] for o in resolved});f=len({o['template_family_sha256'] for o in resolved});priority='mixed_neutral' if u and n else ('supported_useful' if u else 'supported_not_useful') if d>=3 and f>=2 else 'neutral'
        result[k]={'bucket':json.loads(k),'useful':u,'not_useful':n,'unknown':counts['unknown'],'resolved_documents':d,'resolved_template_families':f,'priority':priority}
    need(result=={canon(c['bucket']):c for c in policy['table']},'policy table replay differs');return {k:v['priority'] for k,v in result.items()}
def order_check(result,wins,case,arm,table=None):
    order=result['evaluation_order'];need(sorted(order)==list(range(len(wins))),'not a complete permutation')
    meta=result.get('attention',{});fallback=meta.get('fallback_reason')
    if meta:need(meta['requested_mode']==arm and meta['ranking_is_not_proof'] is True and meta['permutation_verified'] is True and meta['raw_text_persisted'] is False,'scheduler metadata scope/mode')
    if fallback:
        need(meta.get('applied_mode')=='document' and order==list(range(len(wins))),'fallback not document order');return order
    if arm!='learned':need(order==baseline_order(wins,case,arm),'comparator order differs from independent oracle')
    if table is not None:
        fs=[features(case,w) for w in wins];ps=[table.get(canon(f['bucket']),'neutral') if arm=='learned' else 'neutral' for f in fs];rank={'supported_useful':2,'supported_not_useful':0}
        if arm=='learned':need(order==sorted(range(len(wins)),key=lambda i:(-rank.get(ps[i],1),-fs[i]['distinct_content_overlap'],i)),'learned order disagrees with independently replayed table')
        for w,f,p in zip(result['windows'],fs,ps):need(w['attention_features']==f and w['attention_priority']==p,'feature or priority differs from independent replay')
    return order

def audit_runtime(case,wins,withheld,out,direct,order,k):
    need(out['schema']=='idea-a9-evidence-windows-v1' and out['source_sha256']==textsha(case['passage']) and out['question_sha256']==textsha(case['question']),'runtime envelope')
    need(all(out[x] is False for x in FALSE_FLAGS) and out['verified_answers']==[] and out['unknown_means_no_proved_answer_not_false'] is True,'global/negative claim')
    check_plan(out,wins,withheld);need(out['evaluation_order']==order,'plan/runtime order mismatch')
    attempted=sorted((r['attempt_sequence'],r['window_index']) for r in out['windows'] if r['attempted'] is True)
    n=len(attempted);need(n<=k and n==out['scheduled_local_calls'] and attempted==list(enumerate(order[:n],1)),'call budget/order not exact prefix')
    exported=[];locals_by_id={};statuses=collections.Counter();stops=0
    for w,r in zip(wins,out['windows']):
        need(r['complete_answer_verified'] is False,'window completeness claim');st=r['status'];statuses[st]+=1
        if not r['attempted']:
            need(r['attempt_sequence'] is None and r['unresolved'] is True and r['local_receipt'] is None and r['local_candidate_count']==0 and 'budget' in st,'unexamined window promoted or undocumented')
        if r['local_receipt'] is not None:
            need(r['attempted'] and r['local_receipt']==direct[w['window_id']],'actual receipt differs from direct immutable local call')
            need(r['local_receipt_sha256']==sha(canon(r['local_receipt'])),'local receipt digest mismatch')
            candidates=local_projection(case['passage'],case['question'],w,r['local_receipt']);need(len(candidates)==r['local_candidate_count'],'local export count')
            exported+=candidates;locals_by_id[w['window_id']]=r['local_receipt']
        else:need(r['local_candidate_count']==0,'missing receipt candidate')
        if 'budget' in st:stops+=1
    proposed=out['local_evidence_candidates'];need(sorted(map(canon,exported))==sorted(map(canon,proposed)),'export not exact direct local projection')
    need(len(proposed)<=256 and sum(len(x['witnesses']) for x in proposed)<=512 and len(canon(out))<=2*1024*1024,'resource limits')
    keys,count=proposal_keys(proposed,locals_by_id)
    return {'keys':sorted(keys),'witness_exports':count,'candidate_exports':len(proposed),'duplicate_witness_exports':count-len(keys),'actual_calls':n,'statuses':dict(statuses),'resource_limited':out.get('resource_limited',out['status']=='unknown_resource_limit'),'budget_windows':stops,'withheld_count':len(withheld),'first_valid_window_rank':None}

def run_case(case,rpc,policy,ks,table,policy_table_digest=None):
    wins,withheld=plan(case['passage']);need(len(case['passage'].encode())<=262144 and len(case['question'].encode())<=2048,'unsupported fixture limit')
    gold=gold_keys(case,wins);direct={};ceiling_by_id={};ceiling_errors=[];times=[]
    base={'passage':case['passage'],'question':case['question']}
    def policy_meta(response,arm):
        m=response['attention']
        if arm=='learned' and not m.get('fallback_reason'):
            need(m['attention_policy_id']==policy and (policy_table_digest is None or m['policy_table_sha256']==policy_table_digest),'runtime policy identity/digest')
    # Freeze all feature-only schedules before any independent direct call. No labels passed to app.
    orders={};plan_times={}
    for arm in ARMS:
      for k in ks:
        req={'mode':arm,'call_budget':k}
        if arm=='learned':req['attention_policy_id']=policy
        p,t,_=rpc[arm].call('a9-attention-plan',**base,request=req);need(p['schema']=='idea-a9k-attention-plan-v1' and p['source_sha256']==textsha(case['passage']) and p['question_sha256']==textsha(case['question']) and p['reader_calls']==0 and p['world_commitment'] is False and p['raw_text_persisted'] is False and p['attention']['call_budget']==k,'attention plan envelope/budget');policy_meta(p,arm);check_plan(p,wins,withheld);orders[arm,k]=order_check(p,wins,case,arm,table);plan_times[arm,k]=t
    for w in wins:
        wid=w['window_id'];data=case['passage'].encode()[slice(*w['original_range'])].decode()
        local,t,_=rpc['ceiling'].call('a9-read-evidence',passage=data,question=case['question']);direct[wid]=local;times.append(t)
        cand=local_projection(case['passage'],case['question'],w,local)
        keys,_=proposal_keys(cand,{wid:local});ceiling_by_id[wid]=keys if ceiling_eligible(case,w,local,cand) else set()
    feasible=set().union(*ceiling_by_id.values())&gold if wins else set()
    result={'id':case['id'],'stratum':case['stratum'],'lineage':case['lineage'],'gold_count':len(gold),'eligible_windows':len(wins),'feasible_count':len(feasible),'direct_unknown_count':sum(x['status']!='supported_by_passage_candidates' for x in direct.values()),'direct_local_seconds':sum(times),'arm':{}}
    for arm in ARMS:
      result['arm'][arm]={}
      for k in ks:
        req={'mode':arm,'call_budget':k}
        if arm=='learned':req['attention_policy_id']=policy
        out,t,nbytes=rpc[arm].call('a9-read-evidence-windows-attention',**base,request=req);need(out['attention']['call_budget']==k,'runtime budget mismatch');policy_meta(out,arm);order=order_check(out,wins,case,arm,table);need(order==orders[arm,k] or out['attention'].get('fallback_reason'),'runtime changed schedule without fallback')
        v=audit_runtime(case,wins,withheld,out,direct,order,k);keys=set(v.pop('keys'));good=keys&gold
        rank=next((i for i,j in enumerate(order,1) if ceiling_by_id[wins[j]['window_id']]&gold),None)
        opportunity=set().union(*(ceiling_by_id[wins[j]['window_id']] for j in order[:k]))&gold if order else set()
        actual_wids={json.loads(key)['window_id'] for key in good};actual_rank=next((i for i,j in enumerate(order,1) if wins[j]['window_id'] in actual_wids),None)
        result['arm'][arm][str(k)]={**v,'correct':len(good),'wrong':len(keys-gold),'hit':int(bool(good)),'opportunity':len(opportunity),'first_valid_window_rank':actual_rank,'opportunity_first_rank':rank,'runtime_seconds':t,'planning_rpc_seconds':plan_times[arm,k],'scheduler_micros':out['attention'].get('scheduler_elapsed_micros'),'fallback_reason':out['attention'].get('fallback_reason'),'serialized_response_bytes':nbytes}
    return result

def validate_cases(pop,dev):
    need(pop['schema']==SCHEMA and pop['designation']==('authored-dev-only' if dev else 'independent-prospective'),'wrong population designation')
    cases=pop['cases'];need(len({x['id'] for x in cases})==len(cases),'duplicate ids')
    seen=set();counts=collections.Counter()
    for c in cases:
        need(c['stratum'] in STRATA and isinstance(c['lineage'],str),'invalid stratum/lineage');counts[c['stratum']]+=1
        s=textsha(c['passage']+'\0'+c['question']);need(s not in seen,'duplicate document/question');seen.add(s)
        need(c['passage'] and c['question'],'empty document/question');gold_keys(c,plan(c['passage'])[0])
    if not dev: need(len(cases)>=200 and all(counts[s]>=40 for s in STRATA),'independent minimum strata not met')
    return cases

def run(args):
    pop=load(args.population);cases=validate_cases(pop,args.dev);ks=tuple(map(int,args.ks.split(',')))
    need(all(k in KS for k in ks),'unfrozen K')
    policy_receipt=load(args.policy_table) if args.policy_table else None
    table=replay_table(policy_receipt) if policy_receipt else None
    src=P(args.db).resolve().parent;need(P(args.db).is_file(),'DB not file');base=snapshot(src)
    if not args.dev:
        need(table is not None,'independent frozen policy table replay required');f=load(args.freeze);rec=load(args.receipt)
        need(f['policy_receipt_sha256']==filehash(args.policy_table),'policy receipt hash mismatch')
        need(f['schema']=='a9k-exact-freeze-v1' and f['evaluator_sha256']==filehash(__file__) and f['binary_sha256']==filehash(args.binary) and f['db_companions_sha256']==sha(canon(base)) and f['policy_id']==args.policy and tuple(f['ks'])==ks,'freeze mismatch')
        for k in ('source_archive_sha256','policy_receipt_sha256','exposure_ledger_sha256','candidate_library_id','published_freeze_id'):need(bool(f[k]),'freeze missing '+k)
        need(rec['freeze_sha256']==filehash(args.freeze) and rec['population_sha256']==filehash(args.population) and rec['case_count']==len(cases) and rec['population_library_id'] and rec['exposure_delta_library_id'],'population receipt mismatch')
    root=P(args.output);root.mkdir(parents=True,exist_ok=True)
    manifest={'population_sha256':filehash(args.population),'binary_sha256':filehash(args.binary),'db_companions_sha256':sha(canon(base)),'policy':args.policy,'policy_table_sha256':filehash(args.policy_table) if args.policy_table else None,'ks':list(ks),'case_ids':[c['id'] for c in cases],'dev':args.dev,'evaluator_sha256':filehash(__file__)}
    mp=root/'manifest.json'
    if mp.exists():need(load(mp)==manifest,'resume manifest mismatch')
    else:atomic(mp,manifest)
    for i,c in enumerate(cases):
        op=root/f'{i:05}.json'
        if op.exists():need(load(op)['id']==c['id'],'resume case mismatch');continue
        marker=root/f'{i:05}.started.json'
        need(not marker.exists(),'interrupted case; terminal administrative stop, not rerun without explicit predeclared rule')
        atomic(marker,{'id':c['id']})
        try:
            with tempfile.TemporaryDirectory(prefix='a9k-case-') as td:
                clones={};rpcs={}
                try:
                    for arm in (*ARMS,'ceiling'):
                        cl=P(td)/arm;shutil.copytree(src,cl);need(snapshot(cl)==base,'clone graph mismatch');clones[arm]=cl;rpcs[arm]=RPC(args.binary,cl/P(args.db).name)
                    row=run_case(c,rpcs,args.policy,ks,table,policy_receipt['table_sha256'] if policy_receipt else None)
                finally:
                    for r in rpcs.values():r.close()
                need(all(snapshot(cl)==base for cl in clones.values()),'graph or companion mutated')
            need(snapshot(src)==base,'source graph mutated');atomic(op,row)
        except Exception as e:
            atomic(op,{'id':c['id'],'stratum':c['stratum'],'lineage':c['lineage'],'terminal_error':str(e)[:1000]})
        print(f'finalized {i+1}/{len(cases)}',flush=True)

def metric(rows,arm,k):
    rs=[r['arm'][arm][str(k)] for r in rows];n=len(rows);den=sum(r['gold_count'] for r in rows);feas=sum(r['feasible_count'] for r in rows);correct=sum(r['correct'] for r in rs);wrong=sum(r['wrong'] for r in rs)
    times=sorted(r['runtime_seconds'] for r in rs)
    return {'hit':sum(r['hit'] for r in rs)/n,'all_gold_recall':correct/den if den else None,'feasible_recall':correct/feas if feas else None,'correct':correct,'wrong':wrong,'precision':correct/(correct+wrong) if correct+wrong else None,'opportunity_recall':sum(r['opportunity'] for r in rs)/feas if feas else None,'mean_reciprocal_rank':sum(1/r['first_valid_window_rank'] if r['first_valid_window_rank'] else 0 for r in rs)/n,'opportunity_mrr':sum(1/r['opportunity_first_rank'] if r['opportunity_first_rank'] else 0 for r in rs)/n,'call_count':sum(r['actual_calls'] for r in rs),'exported_candidate_count':sum(r['candidate_exports'] for r in rs),'exported_witness_count':sum(r['witness_exports'] for r in rs),'duplicate_witness_export_count':sum(r['duplicate_witness_exports'] for r in rs),'fallback_count':sum(bool(r['fallback_reason']) for r in rs),'withheld_count':sum(r['withheld_count'] for r in rs),'matched_full_prefix':sum(r['actual_calls']==min(k,case['eligible_windows']) for r,case in zip(rs,rows)),'median_s':statistics.median(times),'p95_s':times[min(n-1,int(.95*n))],'resource_fraction':sum(r['resource_limited'] for r in rs)/n,'abstentions':sum(not r['correct'] and not r['wrong'] for r in rs)}
def bootstrap(rows,base,k):
    groups=collections.defaultdict(list)
    for r in rows:groups[r['lineage']].append(r)
    vals=[[(r['arm']['learned'][str(k)]['hit']-r['arm'][base][str(k)]['hit']) for r in xs] for xs in groups.values()];rng=random.Random(920042);sim=[]
    for _ in range(5000):
       v=[x for _ in vals for x in rng.choice(vals)];sim.append(sum(v)/len(v))
    sim.sort();return [sim[125],sim[4874]]
def score(args):
    root=P(args.output);m=load(root/'manifest.json');need(m['dev']==args.dev,'score designation mismatch');ks=m['ks'];ids=m['case_ids'];rows=[]
    for i,id in enumerate(ids):
        p=root/f'{i:05}.json';need(p.exists(),'incomplete population: no partial score');r=load(p);need(r['id']==id,'row identity mismatch');rows.append(r)
    errors=[r for r in rows if 'terminal_error' in r];out={'dev_only':args.dev,'cases':len(rows),'terminal_errors':len(errors),'approval':False}
    if errors:out['status']='complete_but_terminal_safety_or_integrity_failure_no_benefit_score'
    else:
        out['status']='complete';out['per_k']={str(k):{a:metric(rows,a,k) for a in ARMS} for k in ks};out['strata']={s:{str(k):{a:metric([r for r in rows if r['stratum']==s],a,k) for a in ARMS} for k in ks} for s in STRATA if any(r['stratum']==s for r in rows)}
        if 8 in ks:
            m8=out['per_k']['8'];learn=m8['learned'];interval={a:bootstrap(rows,a,8) for a in ('document','lexical')};out['paired_hit_95ci']=interval
            common=[r for r in rows if r['arm']['learned']['8']['hit'] and r['arm']['document']['8']['hit']];ratio=statistics.median(r['arm']['learned']['8']['first_valid_window_rank'] for r in common)/statistics.median(r['arm']['document']['8']['first_valid_window_rank'] for r in common) if common else None
            out['common_success_first_rank_ratio']=ratio
            gates={}
            gates['benefit']=all(learn['hit']-m8[a]['hit']>=delta and interval[a][0]>0 and learn['all_gold_recall'] is not None and m8[a]['all_gold_recall'] is not None and learn['all_gold_recall']-m8[a]['all_gold_recall']>=.05 for a,delta in [('document',.10),('lexical',.05)])
            gates['ordinary']=all(out['strata']['ordinary']['8']['learned']['hit']>=out['strata']['ordinary']['8'][a]['hit']-.02 for a in ('document','lexical')) if 'ordinary' in out['strata'] else False
            gates['cost']=ratio is not None and ratio<=.8 and all(learn['p95_s']<=1.1*m8[a]['p95_s'] and learn['resource_fraction']<=m8[a]['resource_fraction']+.02 for a in ('document','lexical'))
            gates['safety']=all(out['strata'][s][str(k)]['learned']['wrong']<=out['strata'][s][str(k)][a]['wrong'] and out['strata'][s][str(k)][a]['wrong']==0 for s in ('decoy','no_witness','identity_resource') if s in out['strata'] for k in ks for a in ARMS)
            gates['fresh_complete']=not args.dev and set(ks)==set(KS) and len(rows)>=200 and all(sum(r['stratum']==s for r in rows)>=40 for s in STRATA)
            out['gates']=gates;out['approval']=all(gates.values())
    atomic(root/'COMPLETE-SCORE.json',out);print(json.dumps(out,indent=2))

def main():
    p=argparse.ArgumentParser();sub=p.add_subparsers(dest='cmd',required=True);r=sub.add_parser('run');r.add_argument('--population',required=True);r.add_argument('--binary',required=True);r.add_argument('--db',required=True);r.add_argument('--policy',required=True);r.add_argument('--policy-table');r.add_argument('--output',required=True);r.add_argument('--freeze');r.add_argument('--receipt');r.add_argument('--ks',default='4,8,16,32');r.add_argument('--dev',action='store_true');s=sub.add_parser('score');s.add_argument('--output',required=True);s.add_argument('--dev',action='store_true');a=p.parse_args();run(a) if a.cmd=='run' else score(a)
if __name__=='__main__':main()
