"""Fixed categorical V2 receipt diagnostic. Never emits values/paths/IDs/raw rows."""
import hashlib
REASONS=('duplicate_feature_id','duplicate_form_id','duplicate_identity','duplicate_sense_id','empty_feature_list','empty_variant_map','excluded_claims','excluded_glosses','excluded_page_metadata','held_lexical_token','invalid_category','invalid_feature_id','invalid_feature_list','invalid_form','invalid_forms_array','invalid_modified','invalid_page_metadata','invalid_record_identity_or_language','invalid_revision','invalid_sense','invalid_senses_array','invalid_variant','invalid_variant_map','non_english','record_schema_or_identity','resource_unvalidated','unknown_field','unsupported_tag')
DISPOSITIONS=('candidate','duplicate_identity','held','non_english','oversized_unvalidated')
SCOPES=('all','held','held_english')
def need(b,reason):
    if not b: raise ValueError(reason)
def blank():
    return {s:{'records':0,'occurrences':[0]*len(REASONS),'records_with_reason':[0]*len(REASONS)} for s in SCOPES}
def add(d,rec):
    """Fixed names internally only; no source content or record identifiers retained."""
    need(rec.get('schema')=='idea-wikidata-lexical-receipt-v2','diagnostic_v2_receipt_schema')
    disp=rec['disposition'];need(disp in DISPOSITIONS,'diagnostic_unknown_disposition')
    reason_ids=[]
    for h in rec['holds']:
        reason=h['reason'];need(reason in REASONS,'diagnostic_unknown_reason')
        reason_ids.append(REASONS.index(reason))
    scopes=['all']
    if disp=='held':
        scopes.append('held')
        if rec['language']=='Q1860':scopes.append('held_english')
    for s in scopes:
        q=d[s];q['records']+=1
        for i in reason_ids:q['occurrences'][i]+=1
        for i in set(reason_ids):q['records_with_reason'][i]+=1
def validate(d):
    need(type(d) is dict and set(d)==set(SCOPES),'diagnostic_scopes')
    for s in SCOPES:
        q=d[s];need(type(q) is dict and set(q)=={'records','occurrences','records_with_reason'},'diagnostic_schema')
        need(type(q['records']) is int and 0<=q['records']<=10000000,'diagnostic_records')
        for k in ('occurrences','records_with_reason'):
            need(type(q[k]) is list and len(q[k])==len(REASONS) and all(type(v) is int and 0<=v<=1000000000 for v in q[k]),'diagnostic_counts')
        need(all(0<=c<=q['records'] and c<=a for c,a in zip(q['records_with_reason'],q['occurrences'])),'diagnostic_record_count')
    for a,b in [('held_english','held'),('held','all')]:
        need(d[a]['records']<=d[b]['records'] and all(x<=y for k in ('occurrences','records_with_reason') for x,y in zip(d[a][k],d[b][k])),'diagnostic_scope_counts')
def merge(dst,src):
    validate(src)
    for s in SCOPES:
        dst[s]['records']+=src[s]['records']
        for k in ('occurrences','records_with_reason'):
            dst[s][k]=[a+b for a,b in zip(dst[s][k],src[s][k])]
    validate(dst)
def report(d):
    validate(d);return {'scope_order':list(SCOPES),'reason_order':list(REASONS),'counts':d}
def audit_native(path,expected_sha,expected_n,canon,strict_load,line_cap,budget=lambda:None):
    """Separate pass over actual native reference bytes only, no raw source access.
    The input is private, byte hash pinned. Emit only fixed categorical totals."""
    d=blank();h=hashlib.sha256();n=0
    with path.open('rb') as f:
        while True:
            b=f.readline(line_cap+1)
            if not b:break
            need(len(b)<=line_cap and b.endswith(b'\n'),'diagnostic_line_bound')
            v=strict_load(b);need(canon(v)+b'\n'==b,'diagnostic_canonical')
            need(type(v['ordinal']) is int and v['ordinal']==n,'diagnostic_ordinal')
            add(d,v);h.update(b);n+=1
            if n%2048==0:budget()
    need(h.hexdigest()==expected_sha and n==expected_n and d['all']['records']==expected_n,'diagnostic_source_hash_or_count')
    return report(d)
