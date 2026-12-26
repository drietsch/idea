"""Reconstructed R1 source-only independent R2 custody. No I/O.
Private bytes may be supplied only by later frozen authorized runner; no logs."""
import hashlib,json,re,unicodedata
from collections import Counter,defaultdict
class Refuse(ValueError):pass
def require(v,m):
    if not v:raise Refuse(m)
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def digest(x):return hashlib.sha256(canon(x)).hexdigest()
def hash_text(x):return hashlib.sha256(x.encode()).hexdigest()
def strict(data):
    def pairs(xs):
        d={}
        for k,v in xs:
            require(k not in d,'duplicate_json_key');d[k]=v
        return d
    def invalid(_):raise Refuse('nonfinite_json_number')
    return json.loads(data,object_pairs_hook=pairs,parse_constant=invalid)
FIELDS={'premises','premises-FOL','conclusion','story_id','example_id','source','label'}
REASONS={'unexpected_train_schema','invalid_premise_carrier','invalid_raw_conclusion','invalid_source_identifier','empty_normalized_premise','nonaligned_premises','invalid_formula_carrier','duplicate_json_key','nonfinite_json_number'}
def reason(e):return str(e) if str(e)in REASONS else 'invalid_json_or_utf8'
def norm(s):return ''.join(c for c in unicodedata.normalize('NFKC',s).casefold()if c.isalnum())
def fingerprints(s):
    out={s}
    for base in (s,unicodedata.normalize('NFC',s),unicodedata.normalize('NFKC',s)):
        t=base.casefold()
        for v in (t,unicodedata.normalize('NFC',t),unicodedata.normalize('NFKC',t)):
            out.update((v,' '.join(v.split()),''.join(v.split()),''.join(c for c in v if c.isalnum())))
    return {hash_text(t)for t in out if t}
_CONTACT=tuple(re.compile(s,re.I)for s in (
    r"(?<![\w.+-])[\w.+-]+@[\w.-]+\.[A-Za-z]{2,}\b",r"\b(?:https?://|www\.)[^\s]+",r"(?<!\w)@[A-Za-z0-9_]{2,32}\b",
    r"(?<!\d)(?:\+?\d{1,3}[ .-]?)?(?:\(\d{2,4}\)|\d{2,4})[ .-]\d{2,4}[ .-]\d{2,4}(?!\d)",r"(?<!\d)\+?\d{7,15}(?!\d)",
    r"\b\d{1,5}\s+(?:[A-Za-z][A-Za-z.'-]*\s+){1,5}(?:Street|St|Road|Rd|Avenue|Ave|Lane|Ln|Boulevard|Blvd|Drive|Dr|Court|Ct|Way|Terrace|Place|Pl)\b",
    r"\b(?:\d{1,3}\.){3}\d{1,3}\b",r"\b(?:SSN|social security|passport|account|card)\s*(?:no\.?|number|#|:)?\s*[A-Z0-9-]{6,}\b"))
def carrier(p):
    require(isinstance(p,list)and p and all(isinstance(s,str)and s.strip()for s in p),'invalid_premise_carrier');return p
def reconstruct(data,validation):
    require(isinstance(data,bytes)and len(data)<=2_000_000 and len(validation)<=100_000,'custody_input_budget')
    rows=[];malformed=[];text_hash=set();id_hash=set()
    def visit(x):
        if isinstance(x,str):text_hash.update(fingerprints(x));id_hash.add(hash_text(x))
        elif isinstance(x,list):
            for y in x:visit(y)
        elif isinstance(x,dict):
            for k,v in x.items():visit(k);visit(v)
    for l,line in enumerate(data.splitlines(),1):
        try:visit(strict(line))
        except(ValueError,TypeError,UnicodeError):id_hash.add(hashlib.sha256(line).hexdigest())
        try:
            x=strict(line);require(isinstance(x,dict)and set(x)==FIELDS,'unexpected_train_schema')
            p=x['premises'];require(type(p)is list,'invalid_premise_carrier')
            blank=len(p)==6 and all(type(v)is str for v in p)and sum(not v.strip()for v in p)==1
            if not blank:carrier(p)
            conclusion=x['conclusion'];require(isinstance(conclusion,str)and conclusion.strip(),'invalid_raw_conclusion')
            require(type(x['story_id'])is int and type(x['example_id'])is int and isinstance(x['source'],str)and x['source'].strip()and type(x['label'])is str,'invalid_source_identifier')
            available=[s for s in p if s.strip()];ns=sorted({norm(s)for s in available});require(ns and all(ns),'empty_normalized_premise')
        except(ValueError,TypeError,KeyError,UnicodeError)as e:
            malformed.append({'line':l,'line_sha256':hashlib.sha256(line).hexdigest(),'disposition':'malformed_raw','reason':reason(e)});continue
        texts=available+[conclusion];variants=set()
        for s in texts+['\n'.join(available),'\n'.join(texts)]:variants.update(fingerprints(s))
        story=digest(['Yale-LILY/FOLIO','v0.0','train','story_id',x['story_id']]);example=digest(['Yale-LILY/FOLIO','v0.0','train','example_id',x['example_id']]);cat=x['source'].casefold()
        r={'line':l,'uid':digest(['FOLIO','v0.0','train','physical_line',l,hashlib.sha256(line).hexdigest()]),'official_story_id_pin':story,'official_example_id_pin':example,'source_category':cat if cat in ('wikilogic','hyblogic')else'other_or_unrecognized','source_value_pin':digest(x['source']),'premise_group_proxy':digest(ns),'group_keys':sorted({norm(s)for s in texts if len(norm(s))>=24}),'premises':p,'conclusion':conclusion,'validation_match':bool(variants&validation),'contact_like':any(pat.search(s)is not None for s in texts for pat in _CONTACT),'annotation_reason':'blank_premise_carrier'if blank else None,'gold_premises':None,'witnessed_blank_carrier':blank}
        if not blank:
            try:
                g=x['premises-FOL'];require(type(g)is list,'invalid_formula_carrier');carrier(g);require(len(p)==len(g),'nonaligned_premises');r['gold_premises']=g
            except(ValueError,TypeError,KeyError,UnicodeError)as e:r['annotation_reason']=reason(e)
        rows.append(r)
    adjacency=[set()for _ in rows];lookup={};by_story=defaultdict(list);by_example=defaultdict(list)
    for i,r in enumerate(rows):
        by_story[r['official_story_id_pin']].append(i);by_example[r['official_example_id_pin']].append(i)
        keys=[('story',r['official_story_id_pin']),('example',r['official_example_id_pin']),('premise',r['premise_group_proxy'])]+[('text',x)for x in r['group_keys']]
        for key in keys:
            if key in lookup:
                j=lookup[key];adjacency[i].add(j);adjacency[j].add(i)
            else:lookup[key]=i
    duplicates={i for ids in by_example.values()if len(ids)>1 for i in ids}
    conflicts={i for ids in by_story.values()if len({rows[j]['premise_group_proxy']for j in ids})!=1 or len({rows[j]['source_value_pin']for j in ids})!=1 for i in ids}
    seen=set()
    for i in range(len(rows)):
        if i in seen:continue
        component=set();todo=[i]
        while todo:
            j=todo.pop()
            if j in component:continue
            component.add(j);todo.extend(adjacency[j]-component)
        seen|=component;inds=sorted(component)
        group=digest([rows[j]['uid']for j in inds]);hit=any(rows[j]['validation_match']for j in inds);contact=any(rows[j]['contact_like']for j in inds);broken=any(rows[j]['annotation_reason']is not None for j in inds);conflicting=bool(component&(conflicts|duplicates))
        for j in inds:
            r=rows[j];r['component']=group;r['story_conflict']=j in conflicts;r['duplicate_example_id']=j in duplicates
            if contact:d='contact_like_private'if r['contact_like']else'linked_contact_like_private'
            elif hit:d='validation_overlap'if r['validation_match']else'linked_validation_overlap'
            elif conflicting:d='source_group_conflict'if r['story_conflict']or r['duplicate_example_id']else'linked_source_group_conflict'
            elif malformed:d='malformed_raw_linkage_unresolved'
            elif broken:d='malformed_annotation'if r['annotation_reason']else'linked_malformed_annotation'
            else:d='qualified_annotation_carrier'
            r['disposition']=d
    pairmap={}
    for r in rows:
        if r['disposition']!='qualified_annotation_carrier':continue
        for position,(raw,formula)in enumerate(zip(r['premises'],r['gold_premises'])):
            k=digest([r['component'],raw,formula])
            if k not in pairmap:pairmap[k]={'receipt_id':k,'group':r['component'],'raw':raw,'formula':formula,'origins':[]}
            pairmap[k]['origins'].append({'row_uid':r['uid'],'position':position,'role':'premise'})
    pairs=list(pairmap.values());counts=Counter(r['disposition']for r in rows+malformed)
    q={'raw_rows':len(data.splitlines()),'raw_structural_rows':len(rows),'malformed_raw_rows':len(malformed),'components':len({r['component']for r in rows}),'official_story_ids_available':True,'official_story_count':len(by_story),'source_categories_available':True,'source_category_counts':dict(Counter(r['source_category']for r in rows)),'source_category_not_rights_authority':True,'dispositions':dict(counts),'annotation_reason_counts':dict(Counter(r['annotation_reason']for r in rows if r['annotation_reason']is not None)),'validation_direct_rows':sum(r['validation_match']for r in rows),'contact_direct_rows':sum(r['contact_like']for r in rows),'duplicate_example_rows':sum(r['duplicate_example_id']for r in rows),'source_story_conflict_rows':sum(r['story_conflict']for r in rows),'qualified_groups':len({r['component']for r in rows if r['disposition']=='qualified_annotation_carrier'}),'qualified_rows':counts['qualified_annotation_carrier'],'annotation_pairs':len(pairs),'original_pair_occurrences':sum(len(r['origins'])for r in pairs),'premises_only_teacher':True,'conclusion_gold_available':False,'conclusions_used_as_teacher':0,'labels_forwarded':False,'label_values_used':False,'validation_teacher_used':False,'training_only':True}
    custody={'rows':rows,'malformed':malformed,'train_blob_sha256':hashlib.sha256(data).hexdigest()}
    exposure={'scope':'FOLIO v0 private official TRAIN only; future external test exposure','count':len(text_hash),'id_count':len(id_hash),'text_sha256':sorted(text_hash),'id_sha256':sorted(id_hash)}
    return custody,pairs,q,exposure
