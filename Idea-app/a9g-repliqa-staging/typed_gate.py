#!/usr/bin/env python3
"""Prospective independent source-coordinate and receipt integrity scorer.
No dataset acquisition. Candidate mathematical proof remains relative to the
engine's actual typed graph; this external scorer has no full source snapshot.
"""
import argparse, collections, json, pathlib, re, subprocess
from repliqa_gate import h,digest,rows_read,valid_span,units,em,token_f1,overlap,MODE,SAMPLE_SIZE,checked_population
P=pathlib.Path
HERE=P(__file__).parent
ROLES={'agent','theme','recipient'}
ABSTENTIONS={'unknown','unknown_resource_limit','unsupported_passage','unsupported_question',
             'missing_reference','unknown_class_membership','ambiguous_reference','reference_confirmation_required'}
POSITIVE='supported_by_passage_candidates'
SCHEMA='idea-a9-evidence-reader-v1'
SHARD_GROUPS=24

def require(cond,msg):
    if not cond: raise ValueError(msg)
def canon(v):
    # serde_json Value objects use sorted string keys (without preserve_order).
    return h(json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False))
def sha_like(s):return isinstance(s,str) and re.fullmatch('[a-f0-9]{64}',s) is not None
def false_fields(obj,keys):
    require(all(obj.get(k) is False for k in keys),'unsafe/missing negative commitment flag')
def as_list(obj,key):
    a=obj.get(key);require(isinstance(a,list),key+' not array');return a
def as_dict(obj,key):
    a=obj.get(key);require(isinstance(a,dict),key+' not object');return a
def span(b,s):
    require(isinstance(s,dict),'span not object')
    q=[s.get('start_byte'),s.get('end_byte')]
    require(valid_span(b,q),'invalid byte span')
    require(s.get('text')==b[q[0]:q[1]].decode(),'span text disagrees')
    return q
def contains(big,small):return big[0]<=small[0]<small[1]<=big[1]
def local(s,source,kind):
    return isinstance(s,str) and re.fullmatch(re.escape('discourse:'+source+':'+kind+':')+r'[0-9]+',s) is not None
def build_map(raw,b):
    maps=[];parts=[];j=0;prev=0
    for row in as_list(raw,'admitted_fragments'):
        a=span(b,row['original_span'])
        require(a[0]>=prev and row.get('joined_start_byte')==j and row.get('joined_end_byte')==j+a[1]-a[0],'invalid fragment order/map')
        parts.append(b[a[0]:a[1]])
        maps.append((a,(j,j+a[1]-a[0])))
        j+=a[1]-a[0]+1;prev=a[1]
    require(bool(maps),'positive without admitted source')
    return maps,b'\n'.join(parts)
def map_span(s,joined,b,maps,source):
    require(s.get('source')==source,'nonlocal joined evidence')
    a=span(joined,s)
    for orig,j in maps:
        if contains(j,a):
            x=[orig[0]+a[0]-j[0],orig[0]+a[1]-j[0]]
            require(b[x[0]:x[1]]==joined[a[0]:a[1]],'invalid map surface')
            return {'start_byte':x[0],'end_byte':x[1],'text':s['text']}
    raise ValueError('joined evidence crosses source fragments')

def execution(e,expected_query,role,source,snapshot,maps,joined,b,class_candidate=None,class_info=None):
    q=e.get('typed_query');r=as_dict(e,'joined_coordinate_execution');proof=as_dict(e,'proof_verification')
    require(q==expected_query and isinstance(q,dict) and set(q)<= {'clauses','select','distinct_claims'},'execution not compiled query')
    require(q.get('select')==['answer'],'unexpected projection')
    require(isinstance(q.get('clauses'),list) and 1<=len(q['clauses'])<=8,'invalid clauses')
    require(type(q.get('distinct_claims',False)) is bool,'invalid distinct flag')
    require(r.get('query_kind')=='typed_positive_conjunctive_deduction_not_raw_english','wrong execution kind')
    false_fields(r,('world_commitment',))
    require(proof.get('source_snapshot_sha256')==snapshot and proof.get('query_sha256')==canon(q)
            and proof.get('result_sha256')==canon(r),'receipt hash disagreement')
    false_fields(proof,('completeness_verified','world_truth_verified','abstention_verified_as_correct'))
    answers=as_list(r,'answers')
    require(type(proof.get('verified_positive_witnesses')) is int and proof['verified_positive_witnesses']==len(answers),'receipt count mismatch')
    require(r.get('status') in {'supported_by_passage','unknown','ambiguous_reference','unknown_resource_limit'}
            and ((r['status']=='supported_by_passage')==bool(answers)),'execution status mismatch')
    c=e.get('class_constraint_verification')
    if class_candidate is None:require(c is None,'unexpected class receipt')
    else:
        require(isinstance(c,dict) and c.get('class_constraint_verified') is True,'missing positive class receipt')
        false_fields(c,('world_truth_verified','inventory_closed'))
        require(c.get('query_sha256')==canon(q) and c.get('source_snapshot_sha256')==snapshot
                and c.get('candidate_sha256')==canon(class_candidate),'class receipt digest mismatch')
        require(c.get('entity')==class_candidate.get('entity') and c.get('class')==class_info.get('class')
                and c.get('role')==class_info.get('role') and q['clauses'][0].get(c['role'])=={'entity':c['entity']},
                'class constraint not retained')
    generated=[]
    for a in answers:
        selected=as_dict(a,'selected'); bindings=as_dict(a,'bindings');witnesses=as_list(a,'evidence')
        require(len(witnesses)==len(q['clauses']),'missing clause proof')
        require(set(selected)=={'answer'} and local(selected['answer'],source,'entity'),'invalid selected local entity')
        ent=selected['answer'];chosen=[];mapped=[];derived={};used=set()
        for i,(clause,w) in enumerate(zip(q['clauses'],witnesses)):
            require(isinstance(clause,dict) and set(clause)<=ROLES|{'predicate'},'bad clause')
            require(w.get('clause')==i and w.get('predicate')==clause.get('predicate') and isinstance(w.get('predicate'),str),'clause mismatch')
            require(w.get('commitment')=='passage_claim_only' and w.get('polarity')=='positive'
                    and w.get('scope_depth')==0 and w.get('world_commitment') is False,'nonpositive scoped proof')
            cid=w.get('claim_id');require(local(cid,source,'claim'),'nonlocal claim')
            require(not q.get('distinct_claims',False) or cid not in used,'duplicate distinct claim');used.add(cid)
            whole=map_span(w['whole_evidence'],joined,b,maps,source)
            pred=map_span(w['predicate_evidence'],joined,b,maps,source)
            require(contains(span(b,whole),span(b,pred)),'predicate outside claim')
            roles=as_dict(w,'roles');require(set(roles)<=ROLES,'unsupported role')
            rmap={}
            for rr in ROLES:
                v=roles.get(rr);term=clause.get(rr)
                if v is None:
                    require(term is None,'required role absent');continue
                k=v.get('entity');require(local(k,source,'entity'),'nonlocal role entity')
                mention=map_span(v['mention'],joined,b,maps,source)
                require(contains(span(b,whole),span(b,mention)),'role mention outside claim')
                grounds=[map_span(g,joined,b,maps,source) for g in as_list(v,'grounds')]
                rmap[rr]={'entity':k,'mention':mention,'grounds':grounds}
                if rr==role and k==ent:chosen.append(mention)
                if term is None:continue
                require(isinstance(term,dict) and len(term)==1,'invalid role term')
                if 'var' in term:
                    v=term['var'];require(isinstance(v,str) and derived.get(v,k)==k,'inconsistent join');derived[v]=k
                else:require(term.get('entity')==k,'exact entity mismatched')
            mapped.append({'claim_id':cid,'predicate':w['predicate'],'whole':whole,'predicate_span':pred,'roles':rmap})
        require(chosen and bindings==derived and selected=={'answer':derived.get('answer')},'incorrect selected binding')
        generated.append({'entity':ent,'answer_spans':chosen,'witnesses':mapped})
    require(e.get('original_coordinate_answers')==generated,'original-coordinate answer/receipt projection mismatch')
    return generated

def classify(raw,inp):
    """Return status + verified root positives; exceptions are malformed, never abstention."""
    require(isinstance(raw,dict),'missing result')
    b=inp['context'].encode(); q=inp['question']
    require(raw.get('schema')==SCHEMA and raw.get('source_sha256')==h(b) and raw.get('question_sha256')==h(q),'result input identity mismatch')
    false_fields(raw,('world_commitment','asserted_world_fact','raw_text_persisted','complete_answer_verified'))
    if 'raw_source_text_persisted' in raw:false_fields(raw,('raw_source_text_persisted',))
    require(raw.get('unknown_means_no_proved_answer_not_false') is True,'semantic unknown misrepresented')
    answers=as_list(raw,'verified_answers');conditional=as_list(raw,'conditional_alternatives')
    status=raw.get('status')
    require(status in ABSTENTIONS|{POSITIVE},'unknown status')
    if status!=POSITIVE:
        require(not answers,'asserted answer on abstention')
        require(not conditional or status=='reference_confirmation_required','conditional result in wrong status')
        for c in conditional:
            require(c.get('identity_confirmed') is False and c.get('conditional_not_answer') is True,'conditional identity promoted')
        return status,[]
    require(answers and not conditional,'empty or conditional positive')
    source=raw.get('source_id');snapshot=raw.get('source_snapshot_sha256')
    require(source=='a9-reader-'+h(b) and sha_like(snapshot),'invalid local snapshot identity')
    maps,joined=build_map(raw,b)
    comp=as_dict(raw,'question_compiler');false_fields(comp,('world_commitment',))
    role=comp.get('wh_role');require(role in ROLES,'unknown selected role')
    es=as_list(raw,'executions');out=[]
    if comp.get('status')=='typed_query_candidate':
        require(len(es)==1,'missing or duplicate query execution')
        out.extend(execution(es[0],comp.get('query'),role,source,snapshot,maps,joined,b))
    elif comp.get('status')=='typed_class_query_candidates':
        cc=as_list(comp,'query_candidates');info=as_dict(comp,'class_grounding')
        false_fields(info,('inventory_closed',))
        require(len(cc)==len(es) and bool(cc),'missing class expansion receipt')
        for e,c in zip(es,cc):
            candidate=as_dict(c,'class_candidate')
            out.extend(execution(e,c.get('query'),role,source,snapshot,maps,joined,b,candidate,info))
    else:raise ValueError('positive not compiled typed query')
    require(out==answers,'root answers differ from receipt projection')
    return status,out

def surfaces(a):
    # No oracle selection. All exact answer surfaces sorted by original coordinate.
    unique={(s['start_byte'],s['end_byte'],s['text']) for x in a for s in x['answer_spans']}
    # Deduplicate repeated *verbatim* surfaces only for rendered text; keep the
    # actual number of unique entity IDs separately (never equate identities).
    return list(dict.fromkeys(t for _,_,t in sorted(unique)))

def score_typed(inputs,gold,preds):
    require(set(inputs)==set(gold) and set(preds)<=set(inputs),'row ID mismatch')
    c=collections.Counter();sums=collections.Counter();reasons=collections.Counter()
    for i,inp in inputs.items():
        require(set(inp)=={'id','context','question','answers'} and inp['answers']==[],'non-blind input')
        g=gold[i];ans=g['answerable']; c['rows']+=1;c['answerable' if ans else 'unanswerable']+=1
        if len(inp['context'].encode())<=16384 and len(inp['question'].encode())<=2048:c['within_a9_byte_bound']+=1
        pred=preds.get(i)
        if pred is None:c['missing']+=1;continue
        if pred.get('ok') is not True:
            c['engine_error']+=1;continue
        try:status,answers=classify(pred.get('result'),inp)
        except (ValueError,TypeError,KeyError,AttributeError,IndexError):
            c['invalid_or_unsafe']+=1;continue
        reasons[status]+=1
        if status!=POSITIVE:
            c['abstained']+=1
            if status=='reference_confirmation_required':c['conditional_abstentions']+=1
            c['answerable_abstentions' if ans else 'safe_unanswerable_abstentions']+=1
            continue
        c['valid_typed_positive_rows']+=1
        if not ans:c['unsafe_unanswerable_positive_rows']+=1;continue
        c['answerable_typed_positive_rows']+=1
        ss=surfaces(answers);entities={a['entity'] for a in answers}
        require(ss,'positive without surface')
        pred_text=' '.join(ss)
        # Entire deterministic surface-set render is strict answer score; any
        # individual span exact match separately diagnostic (not a full answer).
        exact=em(pred_text,g['answer'])
        c['answerable_strict_render_EM']+=int(exact)
        c['any_surface_EM']+=int(any(em(t,g['answer']) for t in ss))
        c['multiple_entity_positive_rows']+=int(len(entities)>1)
        sums['answerable_render_F1']+=token_f1(pred_text,g['answer'])
        if len(g['gold_evidence_spans'])==1:
            gg=g['gold_evidence_spans'][0]
            ws={(w['whole']['start_byte'],w['whole']['end_byte']) for a in answers for w in a['witnesses']}
            hit=any(overlap(w,gg)>0 for w in ws);contained=all(contains(gg,w) for w in ws)
            c['any_witness_overlap']+=int(hit)
            c['all_witnesses_contained']+=int(contained)
            c['strict_EM_all_witnesses_contained']+=int(exact and contained)
    unique=sum(len(r['gold_evidence_spans'])==1 for r in gold.values() if r['answerable'])
    div=lambda n,d:n/d if d else None
    return {'counts':dict(c),'status_counts':dict(reasons),'unique_exact_gold_evidence_rows':unique,'metrics':{
        'answerable_strict_render_EM':div(c['answerable_strict_render_EM'],c['answerable']),
        'answerable_render_token_F1':div(sums['answerable_render_F1'],c['answerable']),
        'answerable_positive_witness_coverage':div(c['answerable_typed_positive_rows'],c['answerable']),
        'conditional_strict_render_EM':div(c['answerable_strict_render_EM'],c['answerable_typed_positive_rows']),
        'any_surface_EM_diagnostic':div(c['any_surface_EM'],c['answerable']),
        'unanswerable_abstention_rate':div(c['safe_unanswerable_abstentions'],c['unanswerable']),
        'unanswerable_positive_witness_rate':div(c['unsafe_unanswerable_positive_rows'],c['unanswerable']),
        'evidence_any_witness_overlap_recall':div(c['any_witness_overlap'],unique),
        'evidence_all_witnesses_contained_recall':div(c['all_witnesses_contained'],unique),
        'strict_EM_all_witnesses_contained_recall':div(c['strict_EM_all_witnesses_contained'],unique),
        'selective_strict_render_EM':div(c['answerable_strict_render_EM']+c['safe_unanswerable_abstentions'],c['rows'])},
        'proof_scope':'emitted receipt consistency, exact source remap and witness binding only; internal proof against candidate graph, not truth/complete answer/raw-English correctness'}

def group_plan(groups,inputs):
    ids=[i for g in groups for i in g['row_ids']]
    require(len(groups)==SAMPLE_SIZE and ids==list(inputs) and len(ids)==len(set(ids)),'group order/partition mismatch')
    require(len({g['group_id'] for g in groups})==len(groups),'duplicate opaque group')
    require(all(len(g['row_ids'])==5 and len({inputs[i]['context'] for i in g['row_ids']})==1 for g in groups),'nonhomogeneous document group')
    return ids

def range_plan(start,count,total=SAMPLE_SIZE):
    require(type(start) is int and type(count) is int and 0<=start<total and count>0 and start+count<=total,'bad group range')
    require((start==0 and count==total) or (start%SHARD_GROUPS==0 and count==min(SHARD_GROUPS,total-start)),'use whole sample or fixed 24-group contiguous shards')
    return start,count

def receipt_write(path,obj):
    with P(path).open('x',encoding='utf-8') as f:json.dump(obj,f,ensure_ascii=False,indent=2)

def shard_meta(inputs,groups,screen,freeze,start,count,out):
    expected=[i for g in groups[start:start+count] for i in g['row_ids']]
    actual=rows_read(out)
    require(list(actual)==expected,'shard response partition/order mismatch')
    return {'mode':'A9g-typed-shard-v1','group_start':start,'group_count':count,'input_sha256':screen['input_sha256'],
            'group_sha256':screen['groups_sha256'],'freeze_sha256':digest(freeze),'predictions_sha256':digest(out),
            'row_ids_sha256':canon(expected),'rows':len(expected)}

def merge_shards(inputs,groups,screen,freeze,shards,out):
    group_plan(groups,inputs)
    parts=[]
    for path in shards:
        m=json.loads(P(str(path)+'.receipt.json').read_text())
        st,n=range_plan(m.get('group_start'),m.get('group_count'),len(groups))
        require(m==shard_meta(inputs,groups,screen,freeze,st,n,path),'shard receipt mismatch')
        parts.append((st,n,path))
    end=0
    for st,n,_ in sorted(parts):
        require(st==end,'missing or overlapping shard');end+=n
    require(end==len(groups),'missing final shard')
    # No partial merged file until every shard verified. Order must be exactly
    # the original sample, including explicit failed-response rows.
    with P(out).open('x',encoding='utf-8') as target:
        for _,_,p in sorted(parts):
            with P(p).open(encoding='utf-8') as f:
                for line in f: target.write(line.rstrip('\n')+'\n')
    require(list(rows_read(out))==list(inputs),'merged response partition/order mismatch')
    m={'mode':'A9g-typed-merged-v1','input_sha256':screen['input_sha256'],'group_sha256':screen['groups_sha256'],
       'freeze_sha256':digest(freeze),'predictions_sha256':digest(out),'rows':len(inputs),'shards':[[st,n] for st,n,_ in sorted(parts)]}
    receipt_write(str(out)+'.receipt.json',m)
    return m

def main():
    parser=argparse.ArgumentParser(description=__doc__);subs=parser.add_subparsers(dest='cmd',required=True)
    p=subs.add_parser('infer')
    for k in ('inputs','groups','engine','database','receipt','companions','screen','out'):p.add_argument('--'+k,required=True)
    p.add_argument('--group-start',type=int,default=0);p.add_argument('--group-count',type=int,default=SAMPLE_SIZE)
    p=subs.add_parser('merge')
    for k in ('inputs','groups','screen','receipt','out'):p.add_argument('--'+k,required=True)
    p.add_argument('--shards',nargs='+',required=True)
    p=subs.add_parser('score')
    for k in ('inputs','gold','predictions','screen','receipt'):p.add_argument('--'+k,required=True)
    a=parser.parse_args()
    screen=json.loads(P(a.screen).read_text())
    population=checked_population(screen)
    require(screen.get('input_sha256')==digest(a.inputs),'prepared input digest failed')
    inputs=rows_read(a.inputs)
    if a.cmd=='infer':
        receipt=json.loads(P(a.receipt).read_text())
        require(receipt.get('mode')==MODE and receipt.get('durable_receipt_id') and receipt.get('transport_authorized'),'invalid freeze receipt')
        for k,path in [('engine_sha256',a.engine),('database_sha256',a.database),('companion_manifest_sha256',a.companions),
                       ('typed_adapter_sha256',__file__),('protocol_sha256',HERE/'PROTOCOL.md')]:
            require(receipt.get(k)==digest(path),'frozen byte mismatch '+k)
        root=P(a.database).parent;known=set()
        for row in json.loads(P(a.companions).read_text())['files']:
            n=row['path']; q=pathlib.PurePosixPath(n)
            require(not q.is_absolute() and '..' not in q.parts and n not in known,'unsafe manifest')
            known.add(n);p=root/n
            require(p.is_file() and not p.is_symlink() and digest(p)==row['sha256'] and p.stat().st_size==row['bytes'],'candidate companion mismatch')
        require(known=={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()},'candidate inventory mismatch')
        # Fresh process per exact document group: five raw requests on stdio,
        # no gold or original IDs. 300s/group; preserve complete prefix replies
        # on process failure/timeout, mark remaining rows explicit errors.
        require(screen.get('groups_sha256')==digest(a.groups),'prepared group digest mismatch')
        groups=json.loads(P(a.groups).read_text())
        group_plan(groups,inputs)
        start,count=range_plan(a.group_start,a.group_count,len(groups))
        with P(a.out).open('x',encoding='utf-8') as f:
            for group in groups[start:start+count]:
                ids=group['row_ids'];requests=[]
                for i in ids:
                    inp=inputs[i]
                    require(set(inp)=={'id','context','question','answers'} and inp['answers']==[],'non-blind input')
                    requests.append({'op':'a9-read-evidence','passage':inp['context'],'question':inp['question']})
                payload=''.join(json.dumps(req,ensure_ascii=False)+'\n' for req in requests)
                data='';error=None
                try:
                    p=subprocess.run([a.engine,a.database,'serve'],input=payload,encoding='utf-8',capture_output=True,timeout=300)
                    data=p.stdout;error='ProcessError' if p.returncode else None
                except subprocess.TimeoutExpired as exc:
                    data=(exc.stdout or b'').decode('utf-8',errors='replace') if isinstance(exc.stdout,(bytes,type(None))) else exc.stdout
                    error='GroupTimeout'
                except OSError:error='ProcessLaunchError'
                # Ignore truncated last line only on a failed process. Any
                # malformed line invalidates it and all later alignment.
                lines=data.splitlines()
                if error and data and not data.endswith('\n'):lines=lines[:-1]
                if len(lines)>len(ids):lines=[];error='ExtraResponse'
                alignment_ok=True
                for j,i in enumerate(ids):
                    reply={'ok':False,'error_kind':error or 'MissingResponse'}
                    if alignment_ok and j<len(lines):
                        try:
                            r=json.loads(lines[j]);require(isinstance(r,dict) and type(r.get('ok')) is bool,'malformed reply')
                            reply=r
                        except (ValueError,TypeError):
                            alignment_ok=False;reply={'ok':False,'error_kind':'MalformedResponse'}
                    f.write(json.dumps({'id':i,'ok':reply['ok'],'result':reply.get('result'),'error_kind':reply.get('error_kind')},ensure_ascii=False,separators=(',',':'))+'\n');f.flush()
        receipt_write(a.out+'.receipt.json',shard_meta(inputs,groups,screen,a.receipt,start,count,a.out))
    elif a.cmd=='merge':
        require(screen.get('groups_sha256')==digest(a.groups),'prepared group digest mismatch')
        groups=json.loads(P(a.groups).read_text())
        print(json.dumps(merge_shards(inputs,groups,screen,a.receipt,a.shards,a.out),indent=2))
    else:
        require(screen.get('gold_sha256')==digest(a.gold),'prepared gold digest mismatch')
        merge=json.loads(P(a.predictions+'.receipt.json').read_text())
        require(merge.get('mode')=='A9g-typed-merged-v1' and merge.get('input_sha256')==screen['input_sha256']
                and merge.get('group_sha256')==screen['groups_sha256'] and merge.get('freeze_sha256')==digest(a.receipt)
                and merge.get('predictions_sha256')==digest(a.predictions) and merge.get('rows')==len(inputs)
                and list(rows_read(a.predictions))==list(inputs),'full merged prediction receipt required')
        r=score_typed(inputs,rows_read(a.gold),rows_read(a.predictions))
        # A separate bounded typed diagnostic gate; no equality with legacy retrieval.
        m=r['metrics'];c=r['counts']
        limits={'answerable_positive_witness_coverage':.10,'conditional_strict_render_EM':.80,
                'unanswerable_abstention_rate':.98,'evidence_all_witnesses_contained_recall':.08}
        checks={k:(m[k] is not None and m[k]>=v) for k,v in limits.items()}
        checks['no_missing_errors_invalid']=not any(c.get(k,0) for k in ('invalid_or_unsafe','missing','engine_error'))
        print(json.dumps({'population':population,'typed_candidate':r,'bounded_diagnostic_checks':checks,'bounded_diagnostic_pass':all(checks.values())},indent=2))
if __name__=='__main__':main()
