#!/usr/bin/env python3
"""Independent full frozen A10b 54-check interaction audit. Private logs only.

No candidate invocation, learner import, graph access, or mutation.
"""
import argparse,json,hashlib,copy,math
from pathlib import Path
from collections import OrderedDict,Counter
from semantic_audit import *
from fixture_audit import FixtureOracle,load,sha_file,PRIOR,PLAN,EVAL

MAX_LINE=4*1024**2
MAX_RECEIPT=2*1024**2
MAX_REGISTRY=16*1024**2
NEITHER='Neither / not sure'
CHOOSE={2,4,6,10,14,16,18,19,20,22,29,30,36,38,43,44,54}
SELECT={3:None,5:True,15:True,17:True,23:True,24:False,25:False,31:True}
VERIFY={12,13,26,27}
REFUSE={7:'no_scope_selected',11:'invalid_selection',21:'stale_scope_selection',37:'stale_scope_selection',45:'invalid_selection',48:'invalid_selection',49:'no_scope_selected',50:'invalid_selection'}
TRANSPORT={46,47,53}
ERR_REASON={'invalid_selection':'invalid_or_expired_trusted_issuance_handle','stale_scope_selection':'current_exact_descriptor_or_authority_changed','no_scope_selected':'person_chose_neither_or_not_sure','fresh_question':'trusted_extent_selected_and_current_descriptor_revalidated'}

def lines(p):return [json.loads(x)for x in Path(p).read_text().splitlines()]if Path(p).exists()else []
def bsha(s):return hashlib.sha256(s).hexdigest()
def sha_bytes(v):return canon(v).encode()

class BookCache:
    def __init__(self,out):
        self.out=out;self.cache=OrderedDict();self.pins={}
    def get(self,pin):
        generation=pin['logical_sha256'];file=self.out/pin['file']
        require(file.name=='BOOK-'+generation+'.json'and file.parent==self.out/'books','private Book export path not exact generation-addressed')
        if generation in self.pins:
            require(pin==self.pins[generation],'same-generation private Book pin changed')
        else:
            require(sha_file(file)==pin['sha256'],'exact committed Book export file bytes changed')
            self.pins[generation]=pin
        if generation not in self.cache:
            export=load(file);a=QueryAudit(export)
            require(a.book.logical_sha256==generation and a.book.record_count==pin['record_count']and list(a.book.roots)==pin['roots']and len(packed(a.book.book))==export['book_bytes'],'complete committed Book digest/count/roots/bytes mismatch')
            self.cache[generation]=a
            while len(self.cache)>2:self.cache.popitem(last=False)
        self.cache.move_to_end(generation)
        return self.cache[generation]

def check_freeze(out,binary=None):
    f=load(out/'FROZEN-ACTUAL.json')
    require(f['schema']=='a10b-exact-actual-candidate-freeze-v1'and f['candidate_predictions_accessed']is False and f['simulator_only']and not f['independent_human_test']and f['measured_request_denominator']==54 and f['max_requests']==64,'not a valid prospective exact A10b freeze')
    require(all(sha_file(ROOT/p)==h for p,h in f['source_files'].items())and digest(f['source_files'])==f['source_tree_sha256'],'frozen exact source file inventory changed')
    require(digest(f['graph_physical'])==f['graph_physical_sha256'],'clean prior physical graph manifest digest differs')
    require(sha_file(EVAL/'AUTHORED-INSTRUMENT-RECIPES.json')==f['authored_D1_recipes_sha256']and sha_file(EVAL/'AUTHORED-D2-RECIPES.json')==f['authored_D2_recipes_sha256']and sha_file(PLAN/'CHECK-SEQUENCE.json')==f['exact_check_sequence_sha256'],'frozen prospective scenes/check sequence mismatch')
    p=load(out/'PRIVATE-PRIOR.json');require(digest(p)==f['private_prior_selection_sha256']and p['source_hashes']==f['private_prior_archive_hashes'],'private archived exact prior selection mismatch')
    require(all(sha_file(PRIOR/k)==h for k,h in p['source_hashes'].items()),'actual archived prior source evidence differs')
    if binary is not None:require(sha_file(binary)==f['binary_sha256'],'exact frozen binary differs')
    return f,p

def check_setup(group,folder,fixture,prior):
    rr=lines(folder/'SETUP-RPC-RECORDS.jsonl')
    if group in fixture.stages:
        recipe=fixture.stages[group];want=[]
        for si,s in enumerate(recipe['stages']):
            if si==0:q={'op':'a9z-evidence-ingest','ledger':recipe['ledger'],'mutations':s['mutations']}
            else:q={'op':'evidence-apply','id':recipe['ledger'],'mutation':s['mutations'][0]}
            want.append((q,s['cumulative_view']))
        require(len(rr)==len(want),'incomplete authored A8 setup/correction request denominator')
        for r,(q,v)in zip(rr,want):require(r['request']==q and r['response']=={'ok':True,'result':v},'actual A8 mutation/complete result differs from precommitted fixture')
    else:
        if group=='C7_exposed':want=prior['c7']['setup']
        elif group.startswith('A10_exposed'):
            i=next(x['index']for x in fixture.spec['checks']if x['group']==group);want=next(x['prior_setup']for x in prior['adverse']if x['index']==i)
        else:want=[]
        require(len(rr)==len(want),'prior exact restoration request count differs')
        for a,b in zip(rr,want):require(a['request']==b['request']and a['response']==b['response'],'prior exact setup request/result differs')
    return len(rr)

def check_sessions(folder,rr):
    events=lines(folder/'SESSION-EVENTS.jsonl');pairs={}
    require(events,'missing native session lifecycle events')
    outstanding=None
    for e in events:
        n=e['session']
        if e['event']=='open':
            require(outstanding is None and n==len(pairs)+1 and type(e['pid'])is int and e['pid']>0,'nonsequential/overlapping native session open')
            pairs[n]=e['pid'];outstanding=n
        else:
            require(e['event']=='close'and n==outstanding and e['pid']==pairs[n]and e['exitcode']==0,'native service did not close cleanly');outstanding=None
    require(outstanding is None and sorted({r['session']for r in rr})==list(pairs)and [r['session']for r in rr]==sorted(r['session']for r in rr),'query/session lifecycle missing or reordered')
    return pairs

def check_rpc_bytes(r,check,fixture):
    i=check['index'];q=r['request'];raw=r['raw_request_utf8']
    if i==53:
        expected={'op':'clarify-question','request':copy.deepcopy(fixture.request(check))}
        expected['request']['question']='x'*(MAX_LINE+8192)
        data=sha_bytes(expected)
        require(raw is None and q=={'op':'clarify-question','oversize_sha256':bsha(data),'bytes':len(data)}and len(data)>MAX_LINE,'oversized line commitment not exact')
    else:
        require(isinstance(raw,str),'missing exact raw input bytes');data=raw.encode()
        require(len(data)<=MAX_LINE,'valid measured line exceeds bound')
        if i==47:
            require(data==sha_bytes(q)[:-1]+b',"option_handle":'+sha_bytes(q['option_handle'])+b'}','duplicate JSON field raw bytes not actually duplicated')
            pair=json.loads(raw,object_pairs_hook=lambda x:x);require(sum(k=='option_handle'for k,v in pair)==2,'duplicate field control was vacuous')
        else:require(data==sha_bytes(q),'request raw bytes not exact compact JSON')
    require(len(data)==r['request_bytes']and bsha(data)==r['request_sha256'],'actual request byte commitment differs')
    rb=r['response_raw_utf8'].encode();require(bsha(rb)==r['response_sha256']and json.loads(rb)==r['response'] and len(rb)<=MAX_LINE,'actual full response bytes mismatch or transport bound exceeded')
    return q

def check_checkpoint_no_write(folder,rr,fixture,group,cache):
    cp=lines(folder/'GENERATION-CHECKPOINTS.jsonl');nr=lines(folder/'READ-ONLY-CHECKS.jsonl')
    require(len(nr)==len(rr)and [x['check_index']for x in nr]==[x['check_index']for x in rr],'missing before/after no-write check')
    expected_events=['initial_clone']
    if group in fixture.stages:
        recipe=fixture.stages[group]
        events_stages={s['name']:n for n,s in enumerate(recipe['stages'])}
    else:events_stages={}
    by_event={}
    for x in cp:
        require(x['event']not in by_event and digest(x['physical'])==x['physical_sha256'],'generation checkpoint event/hash differs')
        by_event[x['event']]=x
        b=cache.get(x['book']).book
        if x['event']=='initial_clone':
            target=fixture.prior_books['ambiguous-scope']if group=='transport_issuance'else fixture.main
            require(b.book==target.book,'initial branch clone differs from exact authorized prior base')
        if x['event']in events_stages:fixture.verify_stage(group,events_stages[x['event']],b)
    require('initial_clone'in by_event and 'final_before_cleanup'in by_event,'branch generation checkpoint endpoints missing')
    require(all(name in by_event for name in events_stages),'authorized mutation generation checkpoint omitted')
    previous=None
    for r,n in zip(rr,nr):
        i=r['check_index'];before=by_event['before-'+str(i)];after=by_event['after-'+str(i)]
        require(n['exact_no_write']and n['before']==n['after']and n['before_book']==n['after_book'] and n['before']==before['physical']==after['physical']and n['before_book']==before['book']==after['book'],'actual measured query mutated nonlock graph/sidecars or logical Book')
        require(r['book_generation_sha256']==before['book']['logical_sha256'],'query generation does not bind before/after Book')
        # Consecutive requests on an unchanged generation must preserve exact
        # physical file/mode inventory; fixture corrections separately logged.
        if previous is not None and previous['book']==before['book']:require(previous['physical']==before['physical'],'non-query write between same-generation requests')
        previous=after
    require(cp[-1]['event']=='final_before_cleanup'and cp[-1]['book']==previous['book']and cp[-1]['physical']==previous['physical'],'final branch generation changed after final request')
    return {x['check_index']:x['before_book']for x in nr}

def registry_bytes(a):
    p=a['private'];ir=p['clarification_receipt']
    return len(sha_bytes(ir))+len(sha_bytes(a['authority']))+len(sha_bytes(p['handle_to_internal_token']))+len(a['issuance_id'])

class InteractionAudit:
    def __init__(self,out,binary=None):
        self.out=out;self.freeze,self.prior=check_freeze(out,binary)
        self.fixture=FixtureOracle();self.cache=BookCache(out);self.issuances={};self.selected={}
        self.unique_secrets=set();self.prompts={};self.results=[];self.work=[];self.max_registry_count=0;self.max_registry_bytes=0;self.tampers=[]
    def record_issue(self,check,session,result,a,q):
        i=check['index'];x=verify_issue(result,a)
        require(x['request']==q,'clarification exact current raw request differs')
        if i in CHOOSE:
            require(x['issued'] and x['mode']=='choose_extent'and len(x['descriptors'])==2 and len(x['by_handle'])==3,'expected exact two interval choices plus Neither')
            name=check['issuance'];require(name not in self.issuances,'duplicate issuance fixture identity')
            secrets={x['nonce'],x['issuance_id'],*x['by_handle'],*x['private']['handle_to_internal_token'].values()}
            require(len(secrets)==8 and not(self.unique_secrets&secrets),'nonce/opaque handle/internal token reused across issuance')
            self.unique_secrets|=secrets;self.issuances[name]={**x,'session':session,'consumed':False}
            active=[y for y in self.issuances.values()if y['session']==session and not y['consumed']]
            bytes_used=sum(registry_bytes(y)for y in active)
            require(len(active)<=8 and bytes_used<=MAX_REGISTRY,'observed registry issuance/retained byte cap exceeded')
            self.max_registry_count=max(self.max_registry_count,len(active));self.max_registry_bytes=max(self.max_registry_bytes,bytes_used)
            self.prompts[i]=x['presentation']
            # Every tested unchanged physical same-span display is identical
            # even when unknown/true/false evidence, nonce and generation vary.
            if i==38:require(x['presentation']['labels']==['window (ticks 0 < t ≤ 9)','window (ticks 10 < t ≤ 20)',NEITHER] and x['descriptors']!=self.issuances['SCOPE-held']['descriptors'],'changed physical geometry did not produce fresh visibly changed descriptor')
            else:require(x['presentation']==self.prompts[2],'answer/nonce/generation-dependent prompt change')
            self.work.append(x['authority']['work'])
            return {'mode':'choose_extent','choices':2,'raw_rows':x['authority']['candidate_count'],'presentation_sha256':digest(x['presentation'])}
        require(not x['issued'],'ineligible/higher-priority ambiguity granted option handle')
        self.work.append(x['authority']['work'])
        return {'mode':x['mode'],'choices':0,'raw_rows':x['authority']['candidate_count'],'authority_status':x['authority']['status']}
    def chosen_handle(self,issue,choice):
        if choice=='neither':match=[(h,d)for h,d in issue['by_handle'].items()if d is None]
        else:match=[(h,d)for h,d in issue['by_handle'].items()if d is not None and [d['scope']['start'],d['scope']['end']]==list(choice)]
        require(len(match)==1,'fixed input choice not actually issued');return match[0]
    def expected_input_handle(self,check,q):
        i=check['index'];name=check['issuance'];issue=self.issuances[name]
        choice=check.get('choice','neither'if i==49 else [10,20])
        chosen_h,d=self.chosen_handle(issue,choice)
        h=chosen_h
        if i==45:h=self.chosen_handle(self.issuances[check['token_from']],choice)[0]
        if i==48:h=('0'if h[0]!='0'else'1')+h[1:]
        expected={'op':'select-question','issuance_id':issue['issuance_id'],'option_handle':h}
        if i==46:expected['truth']=True
        require(q==expected,'measured selection did not use exact planned previously issued handle')
        return issue,d
    def verify_selected_result(self,check,session,q,res,a):
        i=check['index'];issue,d=self.expected_input_handle(check,q)
        require(issue['session']==session and not issue['consumed'] and d is not None,'positive selection of expired/consumed/untrusted handle')
        require(res.get('schema')=='idea-a10b-selection-v1'and res['status']=='fresh_question'and res['reason']==ERR_REASON['fresh_question']and set(res)=={'schema','status','reason','fresh_request','fresh_result','writes','learning','world_commitment'},'trusted selection wrapper differs')
        verify_no_claims(res);rct=res['fresh_result'];require(res['fresh_request']==rct['selected_request'],'selection wrapper fresh explicit request differs')
        z=verify_selected(rct,a,issue,d);require(z['answer']==SELECT[i] and z['selected_rows']==z['disjoint_rows']==4,'selected independent outcome differs from fixed teacher/complete denominator')
        issue['consumed']=True;self.selected[check['issuance']]={'receipt':rct,'request':rct['request'],'selected_extent':rct['selected_request']['scope']['extent'],'session':session,'generation':z['generation_sha256']}
        # D1 held early/late and permutation selections really cross exact
        # current evidence generations; never replay an old answer.
        if i in (23,24,31):
            require(issue['authority']['generation_sha256']!=z['generation_sha256'],'held handle test did not cross a real graph revision')
        if i in (3,5,15,17,25):require(issue['authority']['generation_sha256']==z['generation_sha256'],'immediate selection changed graph generation')
        self.work.extend([rct['current_authority']['work'],rct['work']])
        return {k:v for k,v in z.items()if k not in ('descriptor','observation_request')}
    def refusal(self,check,session,q,z,a):
        i=check['index'];issue,d=self.expected_input_handle(check,q)
        expected=REFUSE[i]
        require(z['schema']=='idea-a10b-selection-v1'and z['status']==expected and z['reason']==ERR_REASON[expected]and z['fresh_result'] is None and z['fresh_request'] is None,'invalid/expired/stale/Neither handle granted semantic authority')
        verify_no_claims(z)
        if i in (7,49):
            require(issue['session']==session and not issue['consumed']and d is None,'Neither was not a genuine current one-shot offered exit');issue['consumed']=True
        elif i==11:require(issue['session']!=session and not issue['consumed'] and issue['authority']['generation_sha256']==a.book.logical_sha256,'restart control not a genuine unconsumed same-generation expired handle')
        elif i in (21,37):
            require(issue['session']==session and not issue['consumed']and d is not None and issue['authority']['generation_sha256']!=a.book.logical_sha256,'stale selection control not a valid issued handle under changed current generation')
            request=issue['request']['scope'];ledger=request['ledger'];world=request['world']
            if i==21:
                try:a.book.interval_scene(ledger,world)
                except (InvalidEvidence,ValueError,TypeError,KeyError):pass
                else:require(False,'stale certificate control had no genuine invalid current projection')
            else:
                scene=a.book.interval_scene(ledger,world)
                old=d['scope'];actual=[x for x in scene['manifest']['intervals']if x['id']==old['interval_id']]
                require(len(actual)==1 and (actual[0]['start'],actual[0]['end'])!=(old['start'],old['end']),'same-span stale scope handle did not change exact physical descriptor')
            issue['consumed']=True
        elif i==45:
            other=self.issuances[check['token_from']]
            require(issue['session']==other['session']==session and not issue['consumed']and not other['consumed']and q['option_handle']in other['by_handle'] and q['option_handle']not in issue['by_handle'],'foreign handle not genuine different live issuance')
        elif i==48:require(issue['session']==session and not issue['consumed']and q['option_handle']not in issue['by_handle'],'tampered handle valid/genuine control vacuous')
        elif i==50:require(issue['session']==session and issue['consumed'],'one-shot replay control lacked consumed issuance')
        return {'status':expected,'answer':None}
    def verify_request(self,check,session,q,res,a,tamper_log):
        i=check['index'];name=check['receipt'];old=self.selected[name];rct=old['receipt']
        expected={'op':'verify-selected-question','request':old['request'],'selected_extent':old['selected_extent'],'receipt':copy.deepcopy(rct)}
        if i in (51,52):
            fake=expected['receipt'];p=fake['partition'][0]
            if i==51:
                removed=p['disjoint_row_indices'].pop();evidence={'kind':'disjoint','removed_disjoint_row_index':removed}
            else:
                found=None
                for ob in p['selected_grounding']['scope']['objects']:
                    ws=ob['witnesses']
                    if not ws:continue
                    for k in ('id','record_id','artifact_digest','record_sha256','evidence_id'):
                        for ob1 in (ws[0],ws[0].get('record',{})):
                            if k in ob1:found=(ob1,k);break
                        if found:break
                    if found:break
                require(found is not None,'genuine selected positive witness pin unavailable for tamper')
                ob,k=found;before=ob[k];after=before+1 if type(before)is int else ('0'if before[0]!='0'else'1')+before[1:];require(before!=after,'vacuous witness change')
                ob[k]=after;evidence={'kind':'witness','field':k,'before':before,'after':after}
            fake['receipt_sha256']=digest({k:v for k,v in fake.items()if k!='receipt_sha256'})
            require(q==expected and fake!=rct and q['receipt']['receipt_sha256']!=rct['receipt_sha256']and not res.get('ok'),'actual nonvacuously modified/resealed receipt was accepted or not actually sent')
            want={'check_index':i,'original_receipt_sha256':rct['receipt_sha256'],'tampered_receipt_sha256':fake['receipt_sha256'],'nonvacuous':True,**evidence}
            require(tamper_log[i]==want,'actual tamper log commitment mismatch')
            require(old['generation']==a.book.logical_sha256,'tamper rejection confounded by changed generation')
            require(verify_selected(rct,a)['receipt_sha256']==rct['receipt_sha256'],'genuine old same-generation receipt no longer independently valid')
            try:verify_selected(fake,a)
            except InvalidEvidence:pass
            else:require(False,'independent auditor accepted altered selected/disjoint proof')
            self.tampers.append(i);return {'status':'tampered_receipt_rejected','same_generation':True}
        require(q==expected,'cold semantic verification did not provide genuine exact prior selected receipt')
        if i==28:
            require(not res.get('ok')and old['generation']!=a.book.logical_sha256,'stale generation not genuinely rejected')
            new=self.selected['D1-hold-early'];require(new['generation']==a.book.logical_sha256 and new['receipt']['answer']==rct['answer']==True and new['selected_extent']==old['selected_extent']and new['request']==old['request'],'same-answer stale-generation rejection nonvacuity')
            return {'status':'stale_generation_rejected','same_answer_still_true':True}
        require(session!=old['session']and old['generation']==a.book.logical_sha256,'cold verification not fresh process on identical semantic generation')
        require(res.get('ok')is True,'exact current cold semantic receipt refused')
        z=res['result'];require(z=={'status':'verified_exact_current_selected_question_receipt','proposal_status':rct['status'],'receipt_sha256':rct['receipt_sha256'],'generation_sha256':a.book.logical_sha256,'semantic_receipt_only':True,'historical_handle_authenticated':False,'human_semantics_acquired':False,'world_commitment':False},'cold verifier altered answer authority or claimed expired historical handle')
        require(verify_selected(rct,a)['receipt_sha256']==rct['receipt_sha256'],'cold old receipt not independently reconstructible')
        self.work.append(rct['work'])
        return {'status':z['status'],'semantic_only':True,'receipt_sha256':z['receipt_sha256']}
    def run(self):
        out=self.out;fix=self.fixture;allcheck=fix.spec['checks'];groups=list(dict.fromkeys(x['group']for x in allcheck))
        basepin=load(out/'base-setup/BOOK-PIN.json');base=self.cache.get(basepin).book
        require(base.book==fix.main.book and base.logical_sha256==self.freeze['base_book_logical_sha256'],'actual base clone not exact previous A10 committed Book')
        base_setup=lines(out/'base-setup/SETUP-RPC-RECORDS.jsonl');want=self.prior['base_partial']
        require(len(base_setup)==len(want)and all(a['request']==b['request']and a['response']==b['response']for a,b in zip(base_setup,want)),'exact prior base partial restoration differed')
        all_rows={};setup_count=len(base_setup);peak=0;elapsed=[];sessions=0
        for group in groups:
            folder=out/group;rr=lines(folder/'RPC-RECORDS.jsonl');checks=[x for x in allcheck if x['group']==group]
            require([r['check_index']for r in rr]==[x['index']for x in checks],'missing, duplicate or reordered precommitted actual checks in '+group)
            setup_count+=check_setup(group,folder,fix,self.prior)
            pairs=check_sessions(folder,rr);sessions+=len(pairs)
            pins=check_checkpoint_no_write(folder,rr,fix,group,self.cache)
            tamper_log={r['check_index']:r for r in lines(folder/'TAMPER-COMMITMENTS.jsonl')}
            require(set(tamper_log)==({51,52}if group=='transport_issuance'else set()),'tamper commitment denominator changed')
            for check,r in zip(checks,rr):
                i=check['index'];require(i not in all_rows and r['group']==group and r['operation']==check['operation'],'actual measured RPC does not bind precommitted exact check')
                q=check_rpc_bytes(r,check,fix);res=r['response'];session=(group,r['session'])
                a=self.cache.get(pins[i]);stage=fix.verify_generation(check,a.book)
                require(a.book.logical_sha256==r['book_generation_sha256'],'actual question response not tied to precise checkpoint generation')
                expected_req=fix.request(check);op=q['op']
                if i in (1,8,9):
                    require(q=={'op':'question','request':expected_req}and res.get('ok')is True,'ordinary A10 request/result missing')
                    z=res['result'];require(a.query(z,expected_req)['verified'],'ordinary legacy query complete actual audit refused')
                    self.work.append(z['work'])
                    if i==1:require(z==fix.c7_receipt,'archived C7 exact ordinary A10 receipt changed')
                    else:
                        p=next(x['probe']for x in z['probes']if x['root_key'].startswith('a9z-interval:'))
                        require(z['answer'] is None and p['reason']=='explicit_interval_extent_disagrees_with_raw_binding'and len(p['rows'])==8,'ordinary A10 silently partitioned existing strict raw bindings')
                    answer={'status':z['status'],'answer':z['answer'],'raw_rows':z['candidate_count'],'original_A10_exact':i==1}
                elif i in CHOOSE or i in range(32,36)or i in range(39,43):
                    require(q=={'op':'clarify-question','request':expected_req}and res.get('ok')is True,'complete clarification request/result missing')
                    answer=self.record_issue(check,session,res['result'],a,expected_req)
                    if i in range(39,43):
                        z=answer['authority_status']
                        require(z=={39:'abstain_stale_relevant',40:'abstain_unresolved_evidence',41:'abstain_contradictory_evidence',42:'abstain_conflicting_programs'}[i],'actual exposed higher-priority refusal no longer genuinely tested')
                elif i in SELECT:
                    require(op=='select-question'and res.get('ok')is True,'valid selection lacks genuine scoped result')
                    answer=self.verify_selected_result(check,session,q,res['result'],a)
                elif i in REFUSE:
                    require(op=='select-question'and res.get('ok')is True,'invalid/stale selection missing typed refusal')
                    answer=self.refusal(check,session,q,res['result'],a)
                elif i in TRANSPORT:
                    if i!=53:
                        issue,d=self.expected_input_handle(check,q)
                        require(issue['session']==session and not issue['consumed']and d is not None,'transport schema control lacks genuine valid live handle')
                    require(res.get('ok')is False and res.get('result') is None,'malformed/oversized transport returned a result')
                    answer={'status':'transport_refusal','bytes':r['request_bytes']}
                elif i in VERIFY or i in (28,51,52):
                    require(op=='verify-selected-question','wrong cold semantic verification route')
                    answer=self.verify_request(check,session,q,res,a,tamper_log)
                else:require(False,'unhandled fixed check index '+str(i))
                peak=max(peak,r['service_peak_rss_kib']or 0);elapsed.append(r['elapsed_seconds'])
                self.results.append({'index':i,'group':group,'operation':r['operation'],'generation_sha256':a.book.logical_sha256,'record_count':a.book.record_count,'passed':True,'fixture':stage,**answer})
                all_rows[i]=r['response_sha256']
                print('independently verified check',i,r['operation'],file=__import__('sys').stderr,flush=True)
        require(sorted(all_rows)==list(range(1,55))and len(self.results)==54,'actual complete prospective 54 denominator missing')
        require(set(self.prompts)==CHOOSE and len(self.selected)==len(SELECT)and self.tampers==[51,52],'choice/selection/tamper inventory incomplete')
        # Stable descriptor provenance across evidence corrections and alias
        # permutation not just labels: fresh actual selected verification above.
        for old,new in (('D1-hold-early','D1-fresh-late'),('PERM-held','PERM-fresh')):
            x=self.issuances[old];y=self.issuances[new]
            require(x['descriptors']==y['descriptors']and x['authority']['generation_sha256']!=y['authority']['generation_sha256']and x['authority']['receipt_sha256']!=y['authority']['receipt_sha256'],'neutral unchanged geometry/meaning descriptor revision control vacuous')
        require(self.selected['D1-before-late']['receipt']['answer'] is True and self.selected['D1-hold-late']['receipt']['answer'] is False and self.prompts[16]==self.prompts[22],'before/after divergent-truth answer-blind prompt control vacuous')
        require(self.selected['C7-early']['receipt']['answer'] is None and self.selected['C7-late']['receipt']['answer'] is True and self.prompts[2]==self.prompts[4],'C7 unknown-vs-true prompt control vacuous')
        require(len(elapsed)==54 and all(t>=0 for t in elapsed) and 0<peak<=768*1024,'actual request or service RSS bounds exceeded')
        maxima={k:max(w[k]for w in self.work)for k in CAP};require(all(maxima[k]<=v for k,v in CAP.items())and all(w['cap_complete']and w['inventory_complete']for w in self.work),'actual complete authority/selected work bounds exceeded')
        # Compare actual full driver outcome, not accept its claim as proof.
        summary=load(out/'SUMMARY.json')
        require(summary['planned']==summary['attempted']==summary['passed_count']==54 and summary['all_passed'] is True and summary['original_clean_graph_unchanged'] is True and summary['human_semantics_acquired'] is False and not summary['independent_human_test'] and sorted(x['index']for x in summary['checks']if x['passed'] and x['attempted'])==list(range(1,55)),'driver recorded blocker or incomplete denominator despite audit')
        require(summary['max_measured_service_peak_rss_kib']==peak,'driver/service log RSS max differs')
        return {'schema':'a10b-independent-full-actual-audit-v1','full_actual_gate_completed':True,'all_gates_passed':True,'planned':54,'verified':54,'exact_bounded_requests':54,'exact_book_generations':len(self.cache.pins),'setup_requests_replayed_from_logs':setup_count,'independently_verified_checks':sorted(self.results,key=lambda r:r['index']),'fresh_selected_receipts':len(SELECT),'selected_raw_rows':sum(x['receipt']['selected_row_count']for x in self.selected.values()),'disjoint_raw_rows':sum(x['receipt']['disjoint_row_count']for x in self.selected.values()),'cold_semantic_verifications':4,'legacy_ordinary_exact_C7':1,'legacy_explicit_strict_refusals':2,'actual_selectable_issuances':len(CHOOSE),'unique_observed_nonce_issuance_handle_token_count':len(self.unique_secrets),'neutral_same_display_issuances':len(CHOOSE)-1,'fresh_geometry_changed_display_issuances':1,'actual_no_write_measured_checks':54,'native_session_lifecycles':sessions,'registry_max_observed_outstanding':self.max_registry_count,'registry_max_observed_serialized_bytes':self.max_registry_bytes,'work_maxima':maxima,'work_caps':CAP,'max_peak_rss_kib':peak,'max_elapsed_seconds':max(elapsed),'p95_all_measured_seconds':sorted(elapsed)[math.ceil(.95*len(elapsed))-1],'receipt_tamper_checks_rejected':2,'measured_oversize_transport_refusal':True,'runtime_aggregate_overflow_gate_claimed':False,'original_frozen_source_files':len(self.freeze['source_files']),'source_freeze_sha256':sha_file(out/'FROZEN-ACTUAL.json'),'source_tree_sha256':self.freeze['source_tree_sha256'],'binary_sha256':self.freeze['binary_sha256'],'native_driver_summary_sha256':sha_file(out/'SUMMARY.json'),'candidate_invocations_from_audit':0,'physical_graph_access_from_audit':False,'human_semantics_acquired':False,'world_commitment':False}
if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('output',type=Path);ap.add_argument('--binary',type=Path,required=True,help='Exact frozen native candidate path; read bytes only, never execute')
    args=ap.parse_args();print(json.dumps(InteractionAudit(args.output,args.binary).run(),sort_keys=True,ensure_ascii=False,indent=2))
