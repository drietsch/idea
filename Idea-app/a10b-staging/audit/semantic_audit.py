"""Actual A10b private issuance and selected-scope semantic receipt checker."""
from descriptor_audit import *
from query_audit import reduction,CAP
from copy import deepcopy

def verify_no_claims(x):
    require(x.get('human_semantics_acquired',False) is False and x.get('world_commitment',False)is False and x.get('learning',False)is False and x.get('writes',0)==0,'unsupported learning, external truth or graph mutation claim')

def verify_issue(result,book_audit):
    """Validate visible/public boundary, private hash, exact actual authority,
    stable descriptor, scoped label/order and secret-to-handle association.
    """
    require(set(result)=={'public','private_receipt'},'clarify exact public/private envelope fields')
    public=result['public'];private=result['private_receipt']
    require(set(public)=={'issuance_id','presentation','option_handles'},'unexpected field leaked in public presentation')
    if private['schema']=='idea-a10b-trusted-issuance-audit-v1':
        exact_hash(private,'issuance_sha256');require(set(private)=={'schema','issuance_id','handle_to_internal_token','clarification_receipt','issuance_sha256'},'invalid complete private trusted audit envelope')
        ir=private['clarification_receipt']
    else:
        ir=private
    if ir['schema']=='idea-a10b-clarification-refusal-v1':
        exact_hash(ir,'receipt_sha256');verify_no_claims(ir)
        require(not ir.get('compact_refusal')and ir['mode']=='withhold'and public=={'issuance_id':None,'presentation':None,'option_handles':[]},'incomplete/compact authority refusal cannot pass full audit')
        authority=ir['authority_receipt'];require(ir['authority_receipt_sha256']==authority['receipt_sha256']and book_audit.query(authority)['verified'],'refused clarification lacks complete independently audited current authority')
        return {'mode':'withhold','issued':False,'presentation':None,'authority':authority,'request':authority['request']}
    require(ir['schema']=='idea-a10b-clarification-receipt-v1','wrong clarification receipt schema')
    exact_hash(ir,'receipt_sha256');verify_no_claims(ir)
    authority=ir['authority_receipt'];require(ir['authority_receipt_sha256']==authority['receipt_sha256'],'issuance authority digest mismatch')
    independently=book_audit.query(authority);require(independently['verified'],'full actual A10 authority not independently verified')
    require(ir['presentation_sha256']==(digest(ir['presentation'])if ir['presentation']is not None else None),'presentation digest mismatch')
    require(public['presentation']==ir['presentation'],'public prompt differs from exact private projection')
    mode=ir['mode'];ds=choices_or_none(authority)
    if ds is not None:
        descriptors,conditional=ds
        require(mode=='choose_extent'and ir['presentation_reason']=='same_span_interval_referent_choices'and ir['conditional_unresolved_point_roots']==conditional and ir['observation_request'] is None,'verified logged interval choices incorrectly represented')
        require(ir['presentation']==presentation(descriptors),'answer-blind visible presentation differs from independent alias geometry')
        require(private['schema']=='idea-a10b-trusted-issuance-audit-v1'and token_hex(public['issuance_id'])and public['issuance_id']==private['issuance_id'],'untrusted or malformed issuance identity')
        require(token_hex(ir['nonce']),'malformed private nonce')
        options=[]
        for d in descriptors:
            t=digest(['a10b-selection-v1',ir['nonce'],authority['receipt_sha256'],authority['generation_sha256'],authority['request'],d['id']])
            options.append({'token':t,'label':d['label'],'descriptor':d})
        options.append({'token':digest(['a10b-selection-v1',ir['nonce'],authority['receipt_sha256'],authority['generation_sha256'],authority['request'],'neither']),'label':'Neither / not sure','descriptor':None})
        require(ir['options']==options,'private exact option and descriptor inventory differs')
        handles=public['option_handles'];mapping=private['handle_to_internal_token']
        require(len(handles)==len(options)and all(set(h)=={'label','option_handle'}for h in handles),'incomplete public opaque choice handle inventory')
        require([h['label']for h in handles]==[o['label']for o in options]and len({h['option_handle']for h in handles})==len(handles)and all(token_hex(h['option_handle'])for h in handles),'opaque choice handles/labels changed')
        require(mapping=={h['option_handle']:o['token']for h,o in zip(handles,options)},'trusted opaque handle-to-exact-option mapping differs')
        require(not(set(mapping)&{o['token']for o in options})and public['issuance_id']not in mapping and ir['nonce']not in mapping,'secret token or issuance ID reused as public handle')
        require(len(canon(private).encode())<=2*1024**2,'whole private issuance exceeds receipt cap')
        return {'mode':mode,'issued':True,'descriptors':descriptors,'conditional_point_roots':conditional,'by_handle':{h['option_handle']:o['descriptor']for h,o in zip(handles,options)},'issuance_id':public['issuance_id'],'nonce':ir['nonce'],'presentation':public['presentation'],'authority':authority,'private':private,'request':authority['request']}
    require(mode!='choose_extent'and public['issuance_id'] is None and public['option_handles']==[]and ir['options']==[]and ir['conditional_unresolved_point_roots']==[],'ineligible ambiguity granted a selectable handle')
    require(private['schema']=='idea-a10b-clarification-receipt-v1','withheld response improperly holds active issuance')
    if mode=='withhold' or mode=='no_clarification':
        require(public['presentation'] is None and ir['observation_request'] is None,'withheld response fabricated display or evidence request')
        if mode=='no_clarification':require(base_complete(authority)and authority['status']=='conditional_executable_consensus','no-clarification status unsupported')
    elif mode=='rephrase_referent':
        require(public['presentation']=={'question':'Which exact referent or logged extent do you mean? Please name it in your own words.','labels':[]}and ir['observation_request'] is None,'unrenderable rephrase prompt')
    elif mode=='request_observation':
        require(base_complete(authority)and authority['status']=='abstain_unresolved_evidence'and len(authority['scope_inventory'])==1,'unsupported direct evidence request')
        s=authority['scope_inventory'][0];require(authority['request']['scope']['extent']==physical_extent(s),'unscoped evidence request')
        gs=[];b0=None
        for rp in authority['probes']:
            p=rp['probe']
            if p['disposition']=='excluded':continue
            require(p['disposition']=='candidate'and rp['root_key'].startswith('a9z-interval:'),'evidence request under unverified relevant authority')
            gs+=p['authority']['groundings'];b=p['authority']['binding_inventory']['bindings'];require(len(b)==1,'evidence request with ambiguous binding')
            b0=b[0]
        scene=authority['inventory']['manifest_catalogue']['interval']['scene'];gap=need_observation(scene,s,gs)
        require(ir['observation_request']==gap and public['presentation']==observation_presentation(scene,gap,b0['class_alias']['phrase'],b0['place_alias']['phrase']),'incorrect typed direct evidence gap')
    else:require(False,'unknown clarification mode')
    verify_no_claims(ir)
    return {'mode':mode,'issued':False,'presentation':public['presentation'],'authority':authority,'request':authority['request']}

def fresh_point_probe(old,selected_extent):
    """Expected full current A10 typed disjointness probe, from independently
    checked historical records. Explicit authenticated interval is checked
    before scene projection for an ever-activated point family descriptor.
    """
    p=old['probe'];a=deepcopy(p['authority'])
    if p['disposition']=='excluded'and p['reason']=='verified_never_activated_inquiry':
        return p
    require(a['ever_activated'] is True and p['disposition']=='unresolved'and p['reason']=='unresolved_query_scene','noncurrent conditional point authority')
    require('query_scene_error'in a,'point blocker missing exact scene diagnostic')
    del a['query_scene_error'];a['authenticated_extent']=selected_extent
    return {'disposition':'excluded','reason':'incompatible_extent_family','scope':None,'rows':[],'authority':a,'work':{'historical_records':0,'truth_evaluations':0,'manifest_projections':0}}

def expected_partition(current,descriptor):
    """Reconstruct every selected and disjoint raw interval row by its physical
    identity, then reevaluate selected binding from independent actual scene,
    raw active models and proof-linked count procedure.
    """
    selected=descriptor['scope'];scene=current['inventory']['manifest_catalogue']['interval']['scene']
    out=[];disjoint=[];scope_rows=[]
    for probe_index,rp in enumerate(current['probes']):
        p=rp['probe'];k=rp['root_key']
        if not k.startswith('a9z-interval:')or p['disposition']=='excluded':continue
        a=p['authority'];bindings=a['binding_inventory']['bindings']
        bis=[i for i,b in enumerate(bindings)if scope(scene,b,'z')==selected]
        require(len(bis)==1,'selected current exact binding identity must exist once per relevant root')
        bi=bis[0];b=bindings[bi];models=a['root_record']['value']['models'];ops=a['root_record']['value']['operators'];hyps=a['active_raw_hypotheses']
        sc=verified_scope(scene,b);ev=scope_evaluation(scene,sc['scope_pin'],models,[hypothesis_key(x)for x in hyps],b,ops)
        g={'binding_index':bi,'scope':sc,'interpretation_inventory':[x['interpretation']for x in ev['interpretation_evaluations']],'evaluation':ev,'refusal':None}
        old_g=[g for g in a['groundings']if g['binding_index']==bi];require(old_g==[g],'current unscoped exact selected grounding mismatch')
        si=[i for i,row in enumerate(p['rows'])if row['scope']==selected];di=[i for i,row in enumerate(p['rows'])if row['scope']!=selected]
        require(si and di and len(si)==len(hyps) and not(set(si)&set(di))and sorted(si+di)==list(range(len(p['rows']))),'raw current selected/disjoint partition not exact, complete and disjoint')
        selected_rows=[]
        for j in si:
            row=p['rows'][j];i=row['identity']['hypothesis_index'];fresh=deepcopy(row);fresh['answer']=ev['interpretation_evaluations'][i]['answer']
            require(fresh==row,'fresh selected raw interpretation differs from current independent unscoped row')
            selected_rows.append(fresh)
        out.append({'root_key':k,'original_probe_index':probe_index,'selected_binding_index':bi,'selected_scope':selected,'selected_grounding':g,'selected_rows':selected_rows,'selected_row_indices':si,'disjoint_row_indices':di,'raw_row_count':len(p['rows']),'selected_extent':physical_extent(selected),
                    'disjoint_reason':'excluded_by_user_selected_extent','full_raw_rows_path':f'current_authority.probes[{probe_index}].probe.rows','full_alias_inventory_path':f'current_authority.probes[{probe_index}].probe.authority.binding_inventory','all_raw_rows_retained':True,'selected_scope_freshly_evaluated':True,'same_span_and_meaning_replayed':True})
        scope_rows+=selected_rows
        for j in di:disjoint.append((k,j,p['rows'][j]))
    require(out and scope_rows,'empty selected partition')
    # No truth from excluded/disjoint rows is included.
    pol={r['answer']for r in scope_rows};unresolved=None in pol;known=pol-{None}
    causes=[]
    if len(known)>1:causes.append('abstain_conflicting_programs')
    if unresolved:causes.append('abstain_unresolved_evidence')
    status=causes[0]if causes else'conditional_executable_consensus'if len(known)==1 else'abstain_unresolved_evidence'
    answer=next(iter(known))if status=='conditional_executable_consensus'else None
    return {'partition':out,'disjoint':disjoint,'selected_rows':scope_rows,'status':status,'answer':answer,'causes':causes,'scene':scene}

def verify_selected(receipt,book_audit,issued=None,chosen=None):
    require(receipt['schema']=='idea-a10b-scoped-selection-receipt-v1','wrong selected scoped receipt schema')
    exact_hash(receipt,'receipt_sha256');verify_no_claims(receipt)
    require(receipt['compact_refusal']is False and receipt['gold_syntax_supplied']is False and len(canon(receipt).encode())<=2*1024**2,'not a complete bounded selected semantic receipt')
    current=receipt['current_authority'];require(book_audit.query(current)['verified'],'current selection lacks independently complete committed A10 authority')
    ds,conditional=derive_choices(current);req=current['request']
    require(receipt['request']==req,'selected original raw request differs from actual current authority')
    sel=receipt['selected_request'];require(sel['question']==req['question']and {k:v for k,v in sel['scope'].items()if k!='extent'}=={k:v for k,v in req['scope'].items()if k!='extent'},'selected explicit scope changed original raw question/locator')
    matched=[d for d in ds if physical_extent(d['scope'])==sel['scope']['extent']]
    require(len(matched)==1,'selected explicit extent not in complete current descriptors');d=matched[0]
    if issued is not None:
        require(chosen==d and req==issued['request']and ds==issued['descriptors']and conditional==issued['conditional_point_roots'],'trusted issued descriptor no longer exact current')
    want=expected_partition(current,d)
    require(receipt['partition']==want['partition'],'selected/disjoint ordered full raw partition or fresh evidence differs')
    require(receipt['generation_sha256']==current['generation_sha256'] and receipt['raw_row_count']==current['candidate_count']==len(want['selected_rows'])+len(want['disjoint'])and receipt['selected_row_count']==len(want['selected_rows'])and receipt['disjoint_row_count']==len(want['disjoint']),'aggregate exact current raw partition size differs')
    require(receipt['descriptor_validation']=={'schema':'idea-a10b-current-selected-descriptor-v1','selected_descriptor':d,'descriptors':ds,'conditional_point_roots':conditional,'selected_extent':sel['scope']['extent'],'original_request_sha256':digest(req),'current_authority_receipt_sha256':current['receipt_sha256'],'generation_sha256':current['generation_sha256']},'current descriptor validation whole scope/meaning/authority commitment differs')
    require(receipt['status']==want['status'] and receipt['answer']==want['answer'],'selected conditional scope reduction truth differs')
    # Exact current raw authority and selected scope evidence remain mandatory.
    verify_scoped_reducer(receipt,current,d,want)
    if want['status']=='abstain_unresolved_evidence'and want['causes']==['abstain_unresolved_evidence']:
        gs=[p['selected_grounding']for p in want['partition']]
        try:
            gap=need_observation(want['scene'],d['scope'],gs);gap['scope_pins']=sorted({g['scope']['scope_pin']for g in gs});prompt=observation_presentation(want['scene'],gap,d['class_alias'],d['place_alias'])
        except Ineligible:gap=prompt=None
    else:gap=prompt=None
    require(receipt['observation_request']==gap and receipt['presentation']==prompt,'selected need-observation presentation not exact neutral independently grounded gap')
    return {'status':want['status'],'answer':want['answer'],'selected_rows':len(want['selected_rows']),'disjoint_rows':len(want['disjoint']),'generation_sha256':current['generation_sha256'],'selected_scope':d['scope'],'receipt_sha256':receipt['receipt_sha256'],'descriptor':d,'observation_request':gap}

def verify_scoped_reducer(receipt,current,d,want):
    selected_request=receipt['selected_request'];extent=selected_request['scope']['extent']
    partitions={p['root_key']:p for p in want['partition']}
    actual=receipt['scoped_probes'];expected=[]
    for j,rp in enumerate(current['probes']):
        k=rp['root_key'];old=rp['probe'];a0=old['authority']
        if k in partitions:
            p=partitions[k]
            auth={'kind':'a10b_selected_interval_authority','original_probe_index':j,'original_authority_sha256':digest(a0),'selected_binding_index':p['selected_binding_index'],'selected_grounding_sha256':digest(p['selected_grounding']),'selected_row_indices':p['selected_row_indices'],'disjoint_row_indices':p['disjoint_row_indices'],'full_raw_rows_retained_in_current_authority':True,'selected_physical_evaluation_replayed':True}
            probe={'disposition':'candidate','reason':'current_user_selected_interval_models','scope':d['scope'],'rows':p['selected_rows'],'authority':auth,'work':{'historical_records':0,'truth_evaluations':0,'manifest_projections':0}}
        else:
            require(k.startswith(('a9x-event:','a9y-factor:')),'unexpected unselected same-family root in fixed pilot')
            q=fresh_point_probe(rp,extent);new=q['authority']
            same=sorted(x for x,v in new.items()if x in a0 and a0[x]==v);changed={x:v for x,v in new.items()if x not in same}
            au={'kind':'a10b_fresh_verified_exclusion','original_probe_index':j,'original_authority_sha256':digest(a0),'unchanged_authority_keys':same,'changed_authority_fields':changed,'fresh_authority_sha256':digest(new)}
            probe={**q,'authority':au}
        expected.append({'root_key':k,'probe':probe})
    require(actual==expected,'fresh exact conditional point exclusion or selected per-model probe differs')
    inv=deepcopy(current['inventory']);inv['manifest_catalogue']['explicit_extent_verified']=True
    summary=receipt['scoped_reduction'];full={**summary,'inventory':inv,'root_keys':current['root_keys'],'probes':actual,'request':selected_request}
    exact_hash(full,'receipt_sha256')
    require(full['schema']=='idea-a10-unified-question-receipt-v1'and full['generation_sha256']==current['generation_sha256']and full['root_count']==len(current['root_keys'])and not full['integrity_errors']and full['request_error'] is None and not full['compact_refusal'] and not full['human_semantics_acquired'] and not full['world_commitment']and not full['gold_syntax_supplied'],'scoped A10 reducer output schema/generation/error differs')
    diagnostic={'trusted_scope_partition':True,'current_authority_receipt_sha256':current['receipt_sha256'],'descriptor_validation_sha256':digest(receipt['descriptor_validation']),'partition_sha256':digest(receipt['partition']),'legacy_ask_invoked':False,'one_shared_generation_meter':True,'no_final_answer_cache':True}
    require(full['diagnostic']==diagnostic,'scoped reducer exact evidence digest/diagnostic differs')
    w=full['base_work'];initial=current['base_work'];changed=('historical_records','truth_evaluations','manifest_projections','retained_pin_bytes')
    require(all(w[k]>=initial[k]for k in changed)and all(w[k]==initial[k]for k in initial if k not in changed),'selected work cap reset or different committed generation counters')
    # Fresh selected evaluation computes every possible count completion
    # (unknown+1 truth evaluations) for every raw selected interpretation.
    fresh_min=sum(x['completion']['unknown']+1 for p in want['partition']for x in p['selected_grounding']['evaluation']['interpretation_evaluations']if x['completion'] is not None)
    require(fresh_min>0 and w['truth_evaluations']>=initial['truth_evaluations']+fresh_min,'fresh selected raw count evaluation unmetered')
    require(w['cap_complete']and w['inventory_complete']and w['scope_resolved']and all(w[k]<=v for k,v in CAP.items()),'combined selected aggregate work cap exceeded')
    reduced=reduction(full)
    for k,v in reduced.items():require(full[k]==v,'independent selected cross-policy scoped reduction differs: '+k)
    require(full['status']==want['status'] and full['answer']==want['answer']and full['causes']==want['causes'] and full['scope_inventory']==[d['scope']] and full['candidate_count']==len(want['selected_rows'])and full['live_candidate_count']==len(want['selected_rows'])and receipt['work']==full['work'],'scoped semantic result/complete candidate denominator differs')
