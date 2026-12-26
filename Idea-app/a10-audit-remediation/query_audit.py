"""Independent A10 census, applicability, raw per-model outputs and reducer."""
from policy_audit import *
from dataclasses import dataclass

def census(book):
    out=[]
    for k,r in book.roots.items():
        children=[]
        for ck,sha in sorted(r['child_record_sha256']):
            children.append({'key':ck,'kind':book.book[ck]['kind'],'sha256':sha})
        out.append({'root_key':k,'family':'a9'+r['family'],'id':r['id'],'kind':r['record']['kind'],'record_sha256':r['root_record_sha256'],'children':children})
    return out

def scope(scene,b,f):
    s={'ledger':scene['ledger'],'world':scene['manifest']['world'],'kind':'interval'if f=='z'else'point_ticks','class_id':b['class_id'],'place_id':b['place_id']}
    if f=='z':s.update(interval_id=b['interval_id'],start=b['endpoints'][0],end=b['endpoints'][1])
    else:s['ticks']=scene['manifest']['times']
    return s
def consensus_scope(rows,point=False):
    if not rows:return None
    return rows[0]if (len(rows)==1 if point else all(s==rows[0]for s in rows))else None
def scene_pin(s):return {'ledger':s['ledger'],'world':s['manifest']['world'],'revision':s['revision'],'revision_digest':s['revision_digest'],'scene_digest':s['scene_digest'],'projected':s}
def safe(f):
    try:return f()
    except (InvalidEvidence,KeyError,ValueError,TypeError,AssertionError):return None
def physical_extent(s):
    if s['kind']=='point_ticks':return {'kind':'point_ticks','ticks':s['ticks']}
    return {k:s[k]for k in ('kind','interval_id','start','end')}

def factor_regions(frame):
    r=prior.split_frame(frame);require(len(frame)<=16 and bool(r[0]) and bool(r[1]),'invalid residual regions or bound')
    return r
def lexical_shapes(root):
    frames=[factor_regions(p['frame'])for p in root['source_pins']];ext=factor_regions(root['binding']['frame'])
    def cuts(xs):
        n=min(map(len,xs));out=[]
        for p in range(n):
            for s in range(n-p):
                a=xs[0][:p];b=xs[0][len(xs[0])-s:]
                if all(x[:p]==a and x[len(x)-s:]==b for x in xs):out.append((a,b))
        return out
    out=[]
    for (a,b),(c,d),swap in I.product(cuts([x[0]for x in frames]),cuts([x[1]for x in frames]),(False,True)):
        s=(a,b,c,d,frames[0][2],swap);qs=set();ts=set()
        for f in frames+[ext]:
            dec=prior.shape_decode(s,f)
            if dec is None:break
            q,t=dec;qs.add(q);ts.add(t)
        else:
            out.append(dict(prefix0=list(a),suffix0=list(b),prefix1=list(c),suffix1=list(d),tail=list(s[4]),swap=swap,q_phrases=[list(q)for q in sorted(qs)],t_phrases=[list(t)for t in sorted(ts)]))
    return out
def lexical_matches(shapes,frame):
    f=safe(lambda:factor_regions(frame))
    if f is None:return []
    out=[]
    for i,s in enumerate(shapes):
        q=prior.shape_decode(prior.wire_shape(s),f)
        if q is not None and list(q[0])in s['q_phrases']and list(q[1])in s['t_phrases']:out.append(i)
    return out
def point_interpretations(models,b):
    f=safe(lambda:factor_regions(b['frame']));out=[]
    for i,m in enumerate(models):
        m=prior.wire_model(m);q=t=c=None
        d=None if f is None else prior.shape_decode(m[0],f)
        if f is None:reason='invalid_residual_regions_or_bound'
        elif d is None:reason='literal_scaffold_mismatch'
        else:
            q,t=d;o=dict(m[1]).get(q);ma=dict(m[2]).get(t)
            reason=None if o is not None and ma is not None else'unknown_temporal_factor'if o is not None else'unknown_quantifier_factor'if ma is not None else'both_factors_unknown'
            if reason is None:c={'operator_id':o,'mask':list(ma)}
        out.append({'model_index':i,'q_phrase':None if q is None else list(q),'t_phrase':None if t is None else list(t),'candidate':c,'refusal':reason})
    return out

def expect(p,d,reason,s=None,rows=None):
    if isinstance(reason,str):reason=(reason,)
    require((p['disposition']==d and p['reason']in reason),f'probe classification differs: actual {p["disposition"]}/{p["reason"]}, expected {d}/{reason}')
    require(p['scope']==s and p['rows']==(rows or []),'probe full raw rows / physical scope differs')

def check_point(book,P,r,p,req,scene):
    fam=r['family'];root=r['record']['value'];id=r['id'];a=p['authority'];ss=req['scope'];e=ss.get('extent')
    # Raw committed record values, or compact exact references (new adapter).
    graph=[{'key':k,'record':book.book[k]}for k in sorted([r['key']]+[x[0]for x in r['child_record_sha256']])]
    if 'root_and_child_records'in a:
        require(a['root_and_child_records']==graph,'point authority record inventory differs')
    else:
        require(a.get('root_record_sha256',r['root_record_sha256'])==r['root_record_sha256'],'point root authority commitment differs')
    desc=a['historical_descriptor']
    require(desc['id']==id and desc['root_key']==r['key']and desc['root_record_sha256']==r['root_record_sha256']and desc['raw']==root['raw']and desc['frame']==root['binding']['frame']and desc['historical_scene']==root['scene']and desc['historical_binding_inventory']==root['binding_inventory'],'historical point raw descriptor differs')
    if 'root_record'in desc:require(desc['root_record']==r['record'],'historical point raw committed record differs')
    shapes=None
    if fam=='y':
        shapes=lexical_shapes(root);require(desc['lexical_superset']==shapes,'complete historical factor lexical scaffold product differs')
        require(len(desc['historical_source_descriptors'])==len(root['source_pins']),'factor source descriptor count differs')
        for pin,sd in zip(root['source_pins'],desc['historical_source_descriptors']):
            old=P.policy(pin['root_key']);sr=old['record'];ar=old['acts'][pin['activation_version']]
            d=sd['descriptor']
            require(d['root_key']==old['key']and d['root_record_sha256']==record_sha(sr)and d['root_record']==sr and d['historical_scene']==sr['value']['scene']and d['frame']==sr['value']['binding']['frame']and d['historical_binding_inventory']==sr['value']['binding_inventory'],'factor nested exact source historical descriptor differs')
            require(sd['historical_activation_key']==pin['activation_key']and sd['historical_activation_record']==ar and sd['historical_history_pins']==pin['history'],'factor nested activation/history record inventory differs')
    if not r['acts']:
        if r['scene_live']and r['proof_live']and r['source_live']:return expect(p,'excluded','verified_never_activated_inquiry')
        return expect(p,'unresolved','unverified_never_activated_inquiry')
    if e and e['kind']=='interval':return expect(p,'excluded','incompatible_extent_family')
    if scene is None:return expect(p,'unresolved','unresolved_query_scene')
    require(a['query_scene']==scene,'current point scene provenance differs')
    inv=point_bindings(req['question'],scene);require(a['query_binding_inventory']==inv,'complete question point alias inventory differs')
    bs=inv['bindings']
    if fam=='x':
        inds=[i for i,b in enumerate(bs)if b['frame']==root['binding']['frame']]
        require(a['matching_binding_indices']==inds,'point frame matching cover inventory differs')
        empty='no_compatible_frame'
    else:
        possible=[[i,lexical_matches(shapes,b['frame'])]for i,b in enumerate(bs)]
        require(a['lexical_superset_matches']==possible,'factor lexical superset cover candidates differ')
        inds=[i for i,m in possible if m];empty='no_compatible_factor_scaffold'
    scopes=[scope(scene,bs[i],fam)for i in inds];s=consensus_scope(scopes,True)
    if not inds:return expect(p,'excluded',empty)
    if not r['active']:
        if 'candidate_scopes'in a:require(a['candidate_scopes']==scopes,'stale potentially relevant scopes differ')
        reason='potentially_applicable_unverified_history'if not r['proof_live']or not r['source_live']else'potentially_applicable_stale_activation'
        if reason=='potentially_applicable_stale_activation':
            require(a.get('contradictory_active_evidence',False)==(r['learning_error']is not None),'point active contradiction marker differs')
        return expect(p,'stale',reason,s)
    act=r['activation'];ops=r['record']['value']['operators'];tables=op_tables(ops)
    require(a['active_policy']==act and a['active_policy_key']==act_key(r['key'],act['version'])and a['source_root_sha256']==r['typed_root_sha256']and a['operators']==ops and a['program_inventory']==P.inventory,'exact live point activation/proof pin differs')
    rows=[];missing=incomplete=False;ambiguous=len(inv['hits'])!=2 or len(bs)!=1;grounds=[];worlds=[];scopes=[]
    if fam=='x':
        for i in inds:
            b=bs[i];s=scope(scene,b,fam);scopes.append(s);sig=signature_point(scene,b);missing|=sig is None
            worlds.append({'binding_index':i,'world_signature':list(sig)if sig is not None else None,'refusal':None if sig is not None else'empty restrictor outside A9x domain'})
            for j,c in enumerate(act['learning']['alive']):
                ans=None if ambiguous or sig is None else point_prediction((tuple(c['mask']),c['operator_id']),sig,tables)
                rows.append({'scope':s,'identity':dict(family='a9x',root_id=id,activation_version=act['version'],binding_index=i,program_index=j,program=c),'answer':ans})
        require(a['world_signatures']==worlds,'point complete world signature provenance differs')
    else:
        models=[x['model']for x in act['learning']['alive']];require(a['model_inventory']==models,'factor raw live model inventory differs')
        for i,b in enumerate(bs):
            ip=point_interpretations(models,b);sig=signature_point(scene,b);anymatch=any(x['candidate']is not None for x in ip)
            grounds.append({'binding_index':i,'interpretations':ip,'world_signature':list(sig)if sig is not None else None,'world_refusal':None if sig is not None else'empty restrictor outside A9x domain','any_compatible_model':anymatch})
            if not anymatch:continue
            s=scope(scene,b,fam);scopes.append(s);missing|=sig is None;incomplete|=any(x['candidate']is None for x in ip)
            for x in ip:
                c=x['candidate'];j=x['model_index'];ans=None if ambiguous or sig is None or c is None else point_prediction((tuple(c['mask']),c['operator_id']),sig,tables)
                rows.append({'scope':s,'identity':dict(family='a9y',root_id=id,activation_version=act['version'],binding_index=i,model_index=j,model=models[j],candidate=c),'answer':ans})
        require(a['groundings']==grounds,'complete factor per-binding/per-model groundings differ')
        if not scopes:return expect(p,'excluded','no_compatible_factor_model')
    require(a['candidate_scopes']==scopes,'exact point candidate scopes differ')
    s=consensus_scope(scopes,True)
    reason='ambiguous_alias_cover'if ambiguous else'incomplete_model_interpretation'if incomplete else'incomplete_point_grounding'if missing else'current_complete_candidate'
    return expect(p,'candidate'if reason=='current_complete_candidate'else'unresolved',reason,s,rows)

def descriptor_scene(s):
    return {'ledger':s['ledger'],'world':s['manifest']['world'],'revision':s['revision'],'revision_digest':s['revision_digest'],'scene_digest':s['scene_digest'],'scene':s}

def z_source_descriptor(book,P,pin,desc):
    r=P.policy(pin['root_key']);rr=r['record'];av=r['acts'][pin['activation_version']]
    require(desc['id']==pin['id']and desc['family']=='a9'+r['family']and desc['root_key']==r['key']and desc['activation_key']==pin['activation_key']and desc['root_scene']==descriptor_scene(rr['value']['scene']),'nested interval source descriptor locator/scene differs')
    if 'source_pin_sha256'in desc:
        require(desc['source_pin_sha256']==digest(pin)and desc['complete_source_pin_in_interval_root']is True and desc['root_record_kind']==rr['kind']and desc['root_record_links']==rr['links']and desc['root_record_sha256']==record_sha(rr)and desc['activation_record_kind']==av['kind']and desc['activation_record_links']==av['links']and desc['activation_record_sha256']==record_sha(av)and desc['activation_value']==av['value'],'nested interval compact immutable source/activation evidence differs')
    else:require(desc['source_pin']==pin and desc['root_record']==rr and desc['activation_record']==av,'nested interval full immutable source evidence differs')
    mm=desc['measurements'];require(len(mm)==pin['through_events'],'nested interval source history denominator differs')
    for i,x in enumerate(mm):
        node=r['obs'][i];require(x['key']==entry_key(r['key'],i)and x['record_sha256']==record_sha(node)and x['scene']==descriptor_scene(node['value']['scene']),'nested interval source historical scene/commitment differs')
        if 'record'in x:require(x['record']==node,'nested full source measurement differs')
        else:require(x['kind']==node['kind']and x['links']==node['links'],'nested compact source measurement kind/links differ')
    children=pin.get('source_pins',[]);require(len(desc['source_descriptors'])==len(children),'nested source descriptor count differs')
    for child,actual in zip(children,desc['source_descriptors']):z_source_descriptor(book,P,child,actual)

def check_z(book,P,r,p,req,scene):
    a=p['authority'];root=r['record']['value'];id=r['id'];e=req['scope'].get('extent')
    require(a['root_key']==r['key'] and a['root_record']==r['record']and a['root_record_sha256']==r['root_record_sha256'],'historical interval exact root descriptor differs')
    z_source_descriptor(book,P,root['source_pin'],a['historical_source_descriptor'])
    for ns,slot in [('historical_measurements','obs'),('historical_activations','acts')]:
        rr=a[ns];want=r[slot];require(len(rr)==len(want),'interval historical child inventory incomplete')
        for i,(x,v)in enumerate(zip(rr,want)):
            k=entry_key(r['key'],i)if slot=='obs'else act_key(r['key'],i)
            require(x['key']==k and x['record_sha256']==record_sha(v)and ('record'not in x or x['record']==v),'interval historical immutable child evidence differs')
    if e and e['kind']=='point_ticks'and r['acts']:return expect(p,'excluded','typed_extent_disjoint')
    models=root['models'];ops=root['operators'];hyps=root['hypotheses'];inv=None;parts=[];rows=[]
    def get_parts(hyp):
        return [interpretations(models,[hypothesis_key(x)for x in hyp],b,ops)for b in inv['bindings']]
    def allrows(ip,answers=None):
        out=[]
        for bi,(b,part)in enumerate(zip(inv['bindings'],ip)):
            s=scope(scene,b,'z')
            for hi,it in enumerate(part):
                out.append({'scope':s,'identity':dict(family='a9z',inquiry_id=id,binding_index=bi,hypothesis_index=hi,**{k:it[k]for k in ('hypothesis','q_phrase','t_phrase','operator_id','operator_evidence_id')}),'answer':None if answers is None else answers[bi][hi]})
        return out
    if scene is not None:
        require(a['query_scene']==scene_pin(scene),'interval current query projection differs')
        inv=interval_bindings(req['question'],grounded_aliases(scene));parts=get_parts(hyps);rows=allrows(parts)
        require(a['binding_inventory']==inv and a['all_historical_hypothesis_interpretations']==parts,'complete historical interval hypothesis/alias inventory differs')
    if inv is not None and not inv['bindings']and r['acts']:return expect(p,'excluded','verified_no_compatible_interval_cover')
    s=consensus_scope([x['scope']for x in rows]);d='stale'if r['acts']else'unresolved'
    if not r['source_live']or not r['proof_live']:return expect(p,d,('current_source_replay_failed','current_source_or_proof_pin_changed'),s,rows)
    if 'current_source_equality'in a:
        require(a['current_source_equality']=={'exact_pin':True,'exact_models':True,'exact_operators':True,'pin_path':'root_record.value.source_pin','models_path':'root_record.value.models','operators_path':'root_record.value.operators'},'interval live proof source equality receipt differs')
    else:
        require(a['current_source_pin']==root['source_pin']and a['current_source_models']==models and a['current_operators']==ops,'interval live proof source pin differs')
    if not r['acts']:
        if not r['scene_live']:return expect(p,'unresolved','never_activated_root_live_evidence_unverified',s,rows)
        if r['learning_error']=='conflict':return expect(p,'unresolved','contradictory_active_evidence',s,rows)
        if r['learning_error']:return expect(p,'unresolved','never_activated_learning_unverified',s,rows)
        return expect(p,'excluded','verified_no_activation')
    if inv is not None and inv['bindings']and not any(x['operator_id']is not None for v in parts for x in v):return expect(p,'excluded','verified_no_compatible_interval_factor')
    if not r['scene_live']:return expect(p,'stale','current_grounded_policy_evidence_changed',s,rows)
    if r['learning_error']=='conflict':return expect(p,'unresolved','contradictory_active_evidence',s,rows)
    if r['learning_error']:return expect(p,'unresolved','current_learning_replay_refused',s,rows)
    if not r['active']:return expect(p,'stale','current_activation_missing_after_revision',s,rows)
    act=r['activation'];hyp=act['learning']['alive'];require(a['current_learning']==act['learning']and a['active_raw_hypotheses']==hyp and a['active_activation']=={'key':act_key(r['key'],act['version']),'activation':act,'record_sha256':record_sha(r['acts'][-1])},'interval live activation and raw hypothesis inventory differs')
    if scene is None:return expect(p,'unresolved','query_interval_scene_unresolved')
    parts=get_parts(hyp)
    # Final frozen adapter retains this complete inventory exactly once, in
    # per-grounding records. Require the exact declared path and compare every
    # ordered raw interpretation; neither absence nor a digest substitutes.
    if 'active_interpretation_inventory' in a:
        actual_parts=a['active_interpretation_inventory']
    else:
        require(a.get('active_interpretation_inventory_path')=='groundings[].interpretation_inventory','missing/noncanonical active interpretation inventory path')
        actual_parts=[g['interpretation_inventory']for g in a['groundings']]
    require(actual_parts==parts,'complete live interval interpretations differ')
    if not any(x['operator_id']is not None for v in parts for x in v):return expect(p,'excluded','verified_no_compatible_active_interval_interpretation')
    rows=allrows(parts);s=consensus_scope([x['scope']for x in rows])
    if e and any(physical_extent(scope(scene,b,'z'))!=e for b in inv['bindings']):return expect(p,'unresolved','explicit_interval_extent_disagrees_with_raw_binding',s,rows)
    grounds=[];answers=[];failed=False;mixed=any(x['operator_id']is None for v in parts for x in v)
    for bi,(b,part)in enumerate(zip(inv['bindings'],parts)):
        sc=safe(lambda:verified_scope(scene,b));ev=None if sc is None else safe(lambda:scope_evaluation(scene,sc['scope_pin'],models,[hypothesis_key(x)for x in hyp],b,ops))
        failed|=ev is None;answers.append([None]*len(part)if ev is None else [x['answer']for x in ev['interpretation_evaluations']])
        g=a['groundings'][bi];require(g['binding_index']==bi and g['scope']==sc and g['interpretation_inventory']==part and g['evaluation']==ev,'interval grounded per-member witness/count-completion inventory differs')
        require((g['refusal']is not None)==(ev is None),'interval scope failure evidence differs')
    require(len(a['groundings'])==len(parts),'interval extra groundings')
    rows=allrows(parts,answers)
    reason='ambiguous_missing_or_extra_interval_alias_cover'if inv['refusal']is not None else'incomplete_interval_model_interpretations'if mixed else'interval_physical_scope_or_evaluation_unresolved'if failed else'current_applicable_interval_models'
    return expect(p,'candidate'if reason=='current_applicable_interval_models'else'unresolved',reason,s,rows)

CAP={'book_records':50000,'authority_record_bytes':128*1024**2,'retained_pin_bytes':32*1024**2,'historical_records':8192,'truth_evaluations':250000,'manifest_projections':64}
def scope_order(s):
    k=s['kind'];common=(0 if k=='point_ticks'else 1,s['ledger'],s['world'])
    return common+(tuple(s['ticks']),s['class_id'],s['place_id'])if k=='point_ticks'else common+(s['interval_id'],s['start'],s['end'],s['class_id'],s['place_id'])
def reduction(receipt):
    """Independent reducer: all nonexcluded scopes; only current candidate rows vote."""
    base=receipt['base_work'];w=dict(base);rows=live=0;scopes={};known=set();stale=contradiction=False;unresolved=not base['scope_resolved']
    for rp in receipt['probes']:
        p=rp['probe'];rs=p['rows'];rows+=len(rs)
        require(len(rs)<=4096 and len({digest(x['identity'])for x in rs})==len(rs),'raw row identity denominator invalid')
        for k in ('historical_records','truth_evaluations','manifest_projections'):w[k]+=p['work'][k]
        if p['disposition']=='excluded':require(not rs,'exclusion emits rows');continue
        if p['scope']is not None:scopes[digest(p['scope'])]=p['scope']
        d=p['disposition']
        if d in ('stale','unresolved'):
            contradiction|=p.get('authority',{}).get('contradictory_active_evidence')is True
            for s in p.get('authority',{}).get('candidate_scopes',[]):scopes[digest(s)]=s
        if d=='stale':stale=True
        elif d=='unresolved':
            if p['reason']=='contradictory_active_evidence':contradiction=True
            else:unresolved=True
        else:require(d=='candidate'and rs,'unknown/no-row disposition')
        for x in rs:
            require(type(x['answer'])is bool or x['answer']is None,'invalid tri-state result')
            scopes[digest(x['scope'])]=x['scope']
            if d=='candidate':
                live+=1
                if x['answer']is None:unresolved=True
                else:known.add(x['answer'])
    if rows>4096 or len(receipt['root_keys'])>32 or any(w[k]>v for k,v in CAP.items()):w['cap_complete']=False
    if receipt['integrity_errors']:w['inventory_complete']=False
    causes=[]
    if receipt['request_error']is not None:causes.append('invalid_request')
    if not w['inventory_complete']or not w['cap_complete']:causes.append('abstain_incomplete_inventory')
    if stale:causes.append('abstain_stale_relevant')
    if len(scopes)>1:causes.append('abstain_ambiguous_scope')
    if contradiction:causes.append('abstain_contradictory_evidence')
    if len(known)>1:causes.append('abstain_conflicting_programs')
    if unresolved:causes.append('abstain_unresolved_evidence')
    status=causes[0]if causes else'unsupported'if not live else'conditional_executable_consensus'if len(known)==1 else'abstain_unresolved_evidence'
    answer=next(iter(known))if status=='conditional_executable_consensus'else None
    return {'status':status,'answer':answer,'causes':causes,'work':w,'candidate_count':rows,'live_candidate_count':live,'scope_inventory':sorted(scopes.values(),key=scope_order),'scope_count':len(scopes)}

class QueryAudit:
    def __init__(self,export):
        self.book=BookAudit(export);self.expected=census(self.book);self.P={}
    def query(self,r,request=None):
        book=self.book
        require(r['schema']=='idea-a10-unified-question-receipt-v1'and r['generation_sha256']==book.logical_sha256,'query receipt generation/schema mismatch')
        unsigned={k:v for k,v in r.items()if k!='receipt_sha256'}
        require(digest(unsigned)==r['receipt_sha256'],'query whole receipt commitment differs')
        require(not r['human_semantics_acquired']and not r['gold_syntax_supplied']and not r['world_commitment'],'query overclaimed authority')
        if r['compact_refusal']:
            require(r['answer']is None and r['status']=='abstain_incomplete_inventory' and r['complete_receipt_bytes']>2*1024**2,'unsafe compact refusal')
            return {'verified':False,'compact_refusal':True}
        q=r['request'];require(request is None or request==q,'query exact request differs')
        inv=r['inventory'];require(inv['record_count']==book.record_count and inv['logical_sha256']==book.logical_sha256 and inv['roots']==self.expected,'complete root/child census differs from committed Book')
        keys=list(book.roots);require(r['root_keys']==keys and [x['root_key']for x in r['probes']]==keys and r['root_count']==len(keys),'root/probe ordering or denominator differs')
        loc=q['scope'];ledger,world=loc['ledger'],loc['world'];extent=loc.get('extent')
        point=safe(lambda:book.point_scene(ledger,world));interval=safe(lambda:book.interval_scene(ledger,world))
        cat=book.manifest_catalogue(ledger,world);wire=inv['manifest_catalogue']
        for k,s in [('point',point),('interval',interval)]:
            status='verified'if s is not None else'verified_absent_manifest'if cat[k]['status']=='absent'else'unresolved_projection'
            require(wire[k]=={'status':status,'scene':s},'actual typed manifest catalogue differs '+k)
        l=safe(lambda:book.ledger(ledger));require(wire['ledger_evidence']==(l[0]if l else None),'complete actual query ledger view differs')
        resolved=extent is None or (extent['kind']=='point_ticks'and point is not None and extent['ticks']==point['manifest']['times'])or (extent['kind']=='interval'and interval is not None and any(i['id']==extent['interval_id']and i['start']==extent['start']and i['end']==extent['end']for i in interval['manifest']['intervals']))
        require(wire['explicit_extent_verified']==resolved and r['base_work']['scope_resolved']==resolved,'explicit extent was not authenticated against current evidence')
        oi=inv['operator_inventory']
        oi={k:v for k,v in oi.items()if k not in ('independent_program_proofs_replayed_this_request','exact_unchanged_record_generation_cache_used')}
        if 'full_inventory'not in oi:
            require(r['answer']is None and not r['work']['inventory_complete'],'unresolved proof inventory granted authority')
            return {'verified':False,'operator_inventory_unresolved':True}
        h=digest(oi)
        if h not in self.P:self.P[h]=Policies(book,oi)
        P=self.P[h];policies=P.all()
        for x in r['probes']:
            k=x['root_key'];p=x['probe'];pr=policies[k]
            if p['authority'].get('not_dispatched') is True:
                require(p['disposition']=='unresolved'and not p['rows']and p['scope']is None,'undispatched probe claimed authority')
                require((not resolved and p['reason']=='explicit_extent_unresolved')or (not r['work']['cap_complete']or not r['work']['inventory_complete']),'unjustified omitted probe')
            elif pr['family']=='z':check_z(book,P,pr,p,q,interval)
            else:check_point(book,P,pr,p,q,point)
        require(not r['integrity_errors']and r['request_error']is None,'malformed actual receipt cannot pass full audit')
        require(r['base_work']['book_records']==book.record_count and r['base_work']['authority_record_bytes']==len(packed(book.book)),'actual committed Book byte/count meter differs')
        want=reduction(r)
        for k,v in want.items():require(r[k]==v,'cross-policy complete reduction differs: '+k)
        return {'verified':True,'roots':len(keys),'rows':r['candidate_count'],'live_rows':r['live_candidate_count'],'status':r['status'],'answer':r['answer']}

def load_json(path):return json.loads(Path(path).read_text())
def main():
    import argparse
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('book',type=Path);parser.add_argument('receipt',type=Path,nargs='+')
    args=parser.parse_args();a=QueryAudit(load_json(args.book));out=[]
    for p in args.receipt:
        data=load_json(p)
        if isinstance(data,dict)and data.get('ok')is True:data=data['result']
        out.append({'file':str(p),'audit':a.query(data)})
    print(json.dumps({'generation':a.book.logical_sha256,'records':a.book.record_count,'audits':out},indent=2,ensure_ascii=False))
if __name__=='__main__':main()
