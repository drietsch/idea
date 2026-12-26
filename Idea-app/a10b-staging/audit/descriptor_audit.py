"""Independent A10b referent/meaning descriptor and neutral prompt oracle.

Consumes the exact unscoped A10 receipt only AFTER the independent A10 Book
and authority auditor has reconstructed its complete raw rows. Never calls
the Rust clarification core, evaluator, learner, registry, or Store.
"""
from pathlib import Path
import sys
ROOT=Path(__file__).resolve().parents[3]
sys.path.insert(0,str(ROOT/'Idea-app/a10-staging/audit'))
sys.path.insert(0,str(ROOT/'Idea-app/a10-audit-remediation'))
from query_audit import QueryAudit,require,digest,physical_extent,scope,scope_order,consensus_scope
from book_audit import InvalidEvidence,packed
from oracle_audit import token_spans,scope_evaluation,verified_scope,grounded_aliases,alias_inventory,hypothesis_key
from collections import Counter

class Ineligible(ValueError): pass
def eligible(v,msg):
    if not v:raise Ineligible(msg)
def canon(v):
    import json
    return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def exact_hash(x,key):
    require(digest({k:v for k,v in x.items()if k!=key})==x[key],f'complete {key} mismatch')
def exact_label(s):
    return isinstance(s,str)and bool(s)and len(s.encode())<=160 and s.strip()==s and not any(ord(c)<32 or 127<=ord(c)<160 for c in s)
def token_hex(x):
    return isinstance(x,str)and len(x)==64 and all(c in '0123456789abcdef'for c in x)
def raw_alias_span(b,kind,hits,raw,manifest):
    a=b[kind+'_alias'];phrase=a['phrase'];identity=b[kind+'_id']
    eligible(a['identity']==identity and a['kind']==kind and exact_label(phrase),'invalid typed alias')
    eligible(sum(x['kind']==kind and x['id']==identity and x['text']==phrase for x in manifest['aliases'])==1,'alias not exactly in current manifest')
    matches=[h for h in hits if h['alias']==a];eligible(len(matches)==1,'ambiguous alias hit')
    h=matches[0];bs,ts=h['byte_span'],h['token_span'];data=raw.encode()
    eligible(0<=bs[0]<bs[1]<=len(data)and data[bs[0]:bs[1]].decode()==phrase,'exact original byte span mismatch')
    eligible(0<=ts[0]<ts[1],'empty or invalid token span')
    return phrase,bs,ts
def descriptor_scope(m,b):
    s={'ledger':m['ledger'],'world':m['world'],'kind':'interval','interval_id':b['interval_id'],'start':b['endpoints'][0],'end':b['endpoints'][1],'class_id':b['class_id'],'place_id':b['place_id']}
    eligible(0<=s['start']<s['end']<=20 and sum(x['id']==s['interval_id']and x['start']==s['start']and x['end']==s['end']for x in m['intervals'])==1,'scope is not an authenticated current interval')
    return s
def base_complete(r):
    return (r.get('schema')=='idea-a10-unified-question-receipt-v1'and not r.get('compact_refusal')and not r.get('integrity_errors')and r.get('request_error')is None and all(r['work'][k] for k in ('scope_resolved','cap_complete','inventory_complete')) and not r['world_commitment']and not r['human_semantics_acquired']and not r['gold_syntax_supplied'])

def derive_choices(r):
    """Return canonical descriptors and conditional point root keys; no truth read."""
    eligible(base_complete(r)and r['status']=='abstain_ambiguous_scope'and r['request']['scope']['extent']is None,'not complete unscoped ambiguity')
    eligible(set(r['causes'])<= {'abstain_ambiguous_scope','abstain_unresolved_evidence'},'higher-priority authority blocker')
    cat=r['inventory']['manifest_catalogue'];eligible(cat['interval']['status']=='verified','missing validated interval manifest')
    scene=cat['interval']['scene'];m=scene['manifest'];request=r['request'];raw=request['question']
    eligible(m['ledger']==request['scope']['ledger']and m['world']==request['scope']['world'],'interval locator mismatch')
    all_scope={};conditional=[];raw_meaning=[];pairs=set();rootscope=[];original_pairs=[]
    for outer in r['probes']:
        p=outer['probe'];key=outer['root_key'];a=p['authority']
        if p['disposition']=='excluded':continue
        if key.startswith(('a9x-event:','a9y-factor:')):
            fam='a9x'if key.startswith('a9x-event:')else'a9y'
            d=a.get('historical_descriptor',{})
            typed=d.get('schema')==('idea-a10-a9x-historical-descriptor-v1'if fam=='a9x'else'idea-a10-a9y-historical-lexical-superset-v1')
            eligible(typed and (d.get('historical_descriptor_replayed')is True if fam=='a9x'else d.get('historical_raw_structure_replayed')is True and d.get('operator_values_used_for_exclusion')is False)and a['family']==fam and d['root_key']==key and d.get('current_semantic_authority_claimed')is False,'unverified point family descriptor')
            eligible(p['disposition']=='unresolved'and p['reason']=='unresolved_query_scene'and p['scope']is None and not p['rows']and not a['candidate_scopes']and cat['point']['status']=='verified_absent_manifest','point unresolved not solely conditionally disjoint')
            conditional.append(key);continue
        eligible(key.startswith('a9z-interval:')and p['disposition']=='unresolved'and p['reason']=='ambiguous_missing_or_extra_interval_alias_cover'and p['rows'],'relevant non-selectable authority')
        eligible(a['query_scene']['scene_digest']==scene['scene_digest']and a['historical_policy_replay_proved']and a['current_proof_validity_claimed']and all(a['current_source_equality'][f]is True for f in ('exact_pin','exact_models','exact_operators')),'interval proof/source not exact current')
        inv=a['binding_inventory'];hs=inv['hits'];bs=inv['bindings'];grounds=a['groundings'];hyps=a['active_raw_hypotheses']
        eligible(2<=len(bs)<=8 and len(hs)==len(bs)+2 and len(grounds)==len(bs)and 0<len(hyps)<=4096,'incomplete or excess binding inventory')
        eligible(Counter(h['alias']['kind']for h in hs)==Counter({'class':1,'place':1,'interval':len(bs)}),'competing class/place alias')
        # A10 already checked each grounding and raw row against actual Book.
        # Independently impose the narrower clarification invariants.
        by_binding={};scope_set=set();first_residue=None;norm0=None
        for bi,b in enumerate(bs):
            residue={k:b[k]for k in ('class_alias','place_alias','before_class','between_class_place','tail')}
            eligible(first_residue is None or residue==first_residue,'competing syntax or role identity')
            first_residue=residue
            s=descriptor_scope(m,b)
            c,cb,ct=raw_alias_span(b,'class',hs,raw,m);p0,pb,pt=raw_alias_span(b,'place',hs,raw,m);iv,ib,it=raw_alias_span(b,'interval',hs,raw,m)
            eligible(cb[1]<=pb[0] and pb[1]<=ib[0]and ct[1]<=pt[0]and pt[1]<=it[0],'overlapping or rearranged raw spans')
            related=[row for row in p['rows']if row['identity']['binding_index']==bi]
            g=[g for g in grounds if g['binding_index']==bi]
            eligible(len(g)==1 and len(related)==len(hyps) and len(g[0]['interpretation_inventory'])==len(hyps),'not every model row in every scope')
            indices=[];norm=[]
            for row in related:
                i=row['identity'];hi=i['hypothesis_index'];eligible(type(hi)is int and 0<=hi<len(hyps) and i['hypothesis']==hyps[hi]and row['scope']==s and i['family']=='a9z'and key=='a9z-interval:'+i['inquiry_id'],'raw identity/binding row differs')
                indices.append(hi)
                matches=[x for x in g[0]['interpretation_inventory']if all(x[k]==i[k]for k in ('hypothesis','operator_id','operator_evidence_id','q_phrase','t_phrase'))and x['refusal']is None]
                eligible(len(matches)==1 and isinstance(i['operator_id'],str)and i['operator_id']and token_hex(i['operator_evidence_id']),'unresolved exact proof identity')
                pair={'operator_id':i['operator_id'],'operator_evidence_id':i['operator_evidence_id'],'program':i['hypothesis']['program']}
                pairs.add(canon(pair))
                norm.append({k:v for k,v in i.items()if k!='binding_index'})
            eligible(sorted(indices)==list(range(len(hyps))),'missing or duplicate unselected model')
            norm.sort(key=canon);eligible(norm0 is None or norm==norm0,'distinct raw executable identities across choices')
            if norm0 is None:
                norm0=norm
                raw_meaning.extend({'root_key':key,'identity':{k:v for k,v in x.items()if k!='operator_evidence_id'}}for x in norm)
            s_key=canon(s);eligible(s_key not in scope_set,'duplicate raw interval cover')
            scope_set.add(s_key)
            d=dict(scope=s,alias=iv,byte_span=ib,token_span=it,class_alias=c,place_alias=p0,label=f"{iv} (ticks {s['start']} < t ≤ {s['end']})")
            eligible(s_key not in all_scope or all_scope[s_key]==d,'competing visible descriptor for one scope')
            all_scope[s_key]=d;by_binding[bi]=s
        eligible(len(p['rows'])==len(bs)*len(hyps),'orphan raw model row')
        rootscope.append(scope_set)
    eligible(len(pairs)==1 and bool(rootscope),'competing executable meanings or absent relevant interval root')
    declared={canon(s)for s in r['scope_inventory']}
    eligible(all(s==declared for s in rootscope)and declared==set(all_scope)and 2<=len(declared)<=8 and len(declared)==r['scope_count'],'complete option denominator differs')
    ds=list(all_scope.values());first=ds[0]
    eligible(all(all(d[k]==first[k]for k in ('alias','byte_span','token_span','class_alias','place_alias'))and all(d['scope'][k]==first['scope'][k]for k in ('ledger','world','class_id','place_id'))for d in ds),'not one exact lexical interval span and physical relation')
    eligible(len({d['label']for d in ds})==len(ds)and len({canon(physical_extent(d['scope']))for d in ds})==len(ds),'duplicate visible display or ambiguous interval extent')
    meaning=digest(sorted(raw_meaning,key=canon))
    for d in ds:
        d['meaning_inventory_sha256']=meaning
        d['id']=digest([d['scope'],d['alias'],d['byte_span'],d['token_span'],d['class_alias'],d['place_alias'],meaning])
    return sorted(ds,key=lambda d:(d['alias'],d['scope']['start'],d['scope']['end'])),sorted(conditional)

def choices_or_none(r):
    try:return derive_choices(r)
    except Ineligible:return None

def presentation(ds):
    return {'question':'Which logged interval do you mean?','labels':[d['label']for d in ds]+['Neither / not sure']}

def need_observation(scene,scope_key,groundings):
    """Conservative independently grounded single-member gap. No answer label."""
    eligible(bool(groundings),'no selected scope grounding')
    scopes=[g['scope']for g in groundings]
    eligible(all(s==scopes[0]for s in scopes)and scopes[0] is not None,'multiple unresolved scope geometries')
    sc=scopes[0]
    eligible(all(sc[k]==scope_key[k]for k in ('class_id','place_id','interval_id','start','end')),'observation request scope mismatch')
    members=[o for o in sc['objects']if o['member']]
    eligible(len(members)==1 and members[0]['coverage']is None,'not an unambiguous single-member incomplete coverage gap')
    ids=[members[0]['object_id']]
    # Must actually affect every selected interpretation's unresolved count
    # completion. A known witnessed count never requests irrelevant evidence.
    for g in groundings:
        ev=g['evaluation']['interpretation_evaluations']
        eligible(ev and all(x['interpretation']['refusal']is None and x['answer'] is None and x['completion']is not None and x['completion']['answer']is None and x['completion']['unknown']>0 and any(m['object_id']==ids[0]and m['value']is None and m['supporting_coverage']is None for m in x['members']) for x in ev),'not a genuinely unresolved member-count completion')
    return {'kind':'complete_transition_coverage','scope':scope_key,'member_ids':ids,'site_pair':[scope_key['place_id'],next(p for p in scene['manifest']['places']if p!=scope_key['place_id'])],'required':['start_occupancy','all_ordered_transition_witnesses','end_occupancy','complete_interval_attestation'],'request_only':True,'writes':0}

def observation_presentation(scene,gap,class_label,site_label):
    scope_key=gap['scope'];m=scene['manifest'];other=gap['site_pair'][1]
    others=sorted({x['text']for x in m['aliases']if x['kind']=='place'and x['id']==other})
    eligible(len(others)==1 and exact_label(others[0]),'unrenderable other-site identity')
    eligible(exact_label(class_label)and exact_label(site_label)and sum(x['kind']=='class'and x['id']==scope_key['class_id']and x['text']==class_label for x in m['aliases'])==1 and sum(x['kind']=='place'and x['id']==scope_key['place_id']and x['text']==site_label for x in m['aliases'])==1,'unrenderable exact class/site alias')
    return {'question':f"Can you provide the complete transition log for the {class_label} between {site_label} and {others[0]} (ticks {scope_key['start']} < t ≤ {scope_key['end']}), including occupancy at both endpoints and all transitions?",'labels':[]}
