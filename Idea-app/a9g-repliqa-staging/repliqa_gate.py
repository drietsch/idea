#!/usr/bin/env python3
"""Offline prospective RepLiQA split-2 novelty-qualified adapter; NO corpus retrieval implemented."""
import argparse, collections, gzip, hashlib, json, pathlib, re
P = pathlib.Path
HERE = P(__file__).parent
META = json.loads((HERE/'metadata.json').read_text())
MODE = 'A9g-RepliQA-2-novel-subpopulation-v1'
SAMPLE_SIZE=240
POPULATION_TARGET="exact-novelty-qualified-complete-document-groups-only"
SAMPLE_SALT='IDEA-A9g-RepliQA-2-novel-subpopulation-document-sample-v1|2026-12-25'
FIELDS = set(META['fields'])

def h(x):
    return hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()

def digest(p):
    d=hashlib.sha256()
    with P(p).open('rb') as f:
        for b in iter(lambda:f.read(1<<20),b''): d.update(b)
    return d.hexdigest()

def norm(x):
    x=x.casefold()
    return {h(''.join(x.split())), h(''.join(c for c in x if c.isalnum()))}

def pieces(x):
    blocks={x,*x.splitlines(),*re.split(r'\n\s*\n',x)}
    return blocks|{s for b in blocks for s in re.split(r'(?<=[.!?])\s+',b)}

def text_hashes(x):
    return set().union(*(norm(y) for y in pieces(x) if any(c.isalnum() for c in y)))

def identity_groups(r):
    # Exact official identifiers/path, and source-qualified derived aliases.
    # Unqualified generic basename/stem still recorded; diagnostic only.
    raw={r['document_id'],r['document_path'],r['question_id']}
    derived={x for v in raw for x in (P(v).name,P(v).stem)}
    strict=raw|{prefix+x for x in raw|derived for prefix in ('ServiceNow/repliqa:','repliqa_2:')}
    def hs(xs):return {h(x) for x in xs|{x.casefold() for x in xs}}
    return hs(strict),hs(derived)-hs(strict)

def identities(r):
    strict,diagnostic=identity_groups(r)
    return strict|diagnostic

def doc_novelty_hashes(x):
    # Substantive fragments exclude common one-word headings/boilerplate.
    # Always hash full document even if short; no change to cumulative ledger.
    full=norm(x);long=set();short=set()
    for chunk in pieces(x)-{x}:
        if not any(c.isalnum() for c in chunk):continue
        target=long if len(re.findall(r'[^\W_]+',chunk,re.UNICODE))>=5 and sum(c.isalnum() for c in chunk)>=25 else short
        target.update(norm(chunk))
    return full|long,short-(full|long)

def freeze(args):
    receipt=json.loads(P(args.receipt).read_text())
    if receipt.get('mode')!=MODE or not all(receipt.get(k) for k in ('freeze_utc','durable_receipt_id','rights_review','transport_authorized')):
        raise ValueError('missing frozen authorization/rights')
    paths={'engine_sha256':args.engine,'database_sha256':args.database,'companion_manifest_sha256':args.companions,
           'source_archive_sha256':args.source_archive,'ledger_sha256':args.ledger,'adapter_sha256':__file__,
           'protocol_sha256':HERE/'PROTOCOL.md','metadata_sha256':HERE/'metadata.json','test_sha256':HERE/'test_authored_gate.py',
           'authored_exposure_sha256':HERE/'DEV-EXPOSURE.json','typed_adapter_sha256':HERE/'typed_gate.py',
           'typed_test_sha256':HERE/'test_typed_gate.py'}
    for k,p in paths.items():
        if receipt.get(k)!=digest(p): raise ValueError('freeze digest mismatch '+k)
    root=P(args.database).parent
    known=set()
    for x in json.loads(P(args.companions).read_text())['files']:
        name=x['path']; q=pathlib.PurePosixPath(name)
        if q.is_absolute() or '..' in q.parts or name in known: raise ValueError('unsafe companion manifest')
        known.add(name); p=root/name
        if not p.is_file() or p.is_symlink() or p.stat().st_size!=x['bytes'] or digest(p)!=x['sha256']: raise ValueError('companion mismatch')
    if known!={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}: raise ValueError('companion inventory mismatch')
    if P(args.asset).stat().st_size!=META['asset_bytes'] or digest(args.asset)!=META['asset_sha256']: raise ValueError('asset mismatch')
    return receipt

MARKERS=frozenset(META['unanswerable_transport_markers'])
def marker_kind(r):
    # Both gold fields must agree on one of the two exact documented transports.
    a=r['answer'];e=r['long_answer']
    if a in MARKERS and e==META['no_long_answer']:
        return 'unanswerable_documented_marker' if a==META['unanswerable'] else 'unanswerable_annotator_sentence'
    if a not in MARKERS and e!=META['no_long_answer']:return 'answerable'
    return 'marker_disagreement'

def schema_ok(r):
    return set(r)==FIELDS and all(isinstance(v,str) and v.strip() for v in r.values())

def transport_counts(rows):
    counts=collections.Counter()
    for r in rows:
        counts['rows']+=1
        counts[marker_kind(r) if schema_ok(r) else 'schema_invalid']+=1
    return dict(counts)

def validate(r):
    if not schema_ok(r):raise ValueError('schema/nonempty field mismatch')
    if marker_kind(r)=='marker_disagreement':raise ValueError('answerability marker disagreement')

def exact_spans(text, fragment):
    b=text.encode(); target=fragment.encode(); at=0; found=[]
    while True:
        i=b.find(target,at)
        if i<0: return found
        found.append([i,i+len(target)]); at=i+1

def stable_id(qid):
    return 'rq2-'+h('RepLiQA-2/'+qid)

def screen(rows, prior_text, prior_ids):
    """No model input/output involved. Reject whole five-question groups."""
    groups=collections.defaultdict(list); qids=set(); exposure_t=set(); exposure_i=set()
    for r in rows:
        validate(r)
        if r['question_id'] in qids: raise ValueError('duplicate question id')
        qids.add(r['question_id']); groups[r['document_id']].append(r)
        exposure_t.update(set().union(*(text_hashes(r[f]) for f in ('document_extracted','question','answer','long_answer') if r[f])))
        exposure_i.update(identities(r))
    duplicate_content=collections.defaultdict(list)
    for doc,rs in groups.items():
        if len(rs)!=5 or any(len({r[k] for r in rs})!=1 for k in ('document_extracted','document_path','document_topic')):
            raise ValueError('incomplete/inconsistent document group')
        duplicate_content[h(''.join(c for c in rs[0]['document_extracted'].casefold() if c.isalnum()))].append(doc)
    duplicate_docs={d for ds in duplicate_content.values() if len(ds)>1 for d in ds}
    inputs=[]; gold=[]; stats=collections.Counter()
    for doc,rs in sorted(groups.items()):
        stats['documents']+=1
        # Gold-free novelty eligibility; gold hashed above for cumulative future ledger.
        reason=[]
        if doc in duplicate_docs: reason.append('within_split_duplicate_document')
        if any(identity_groups(r)[0]&prior_ids for r in rs): reason.append('prior_id')
        if any(identity_groups(r)[1]&prior_ids for r in rs):stats['diagnostic_generic_alias_hit_documents']+=1
        doc_hash,short_hash=doc_novelty_hashes(rs[0]['document_extracted'])
        if short_hash&prior_text:stats['diagnostic_short_document_fragment_hit_documents']+=1
        if doc_hash&prior_text: reason.append('prior_document_or_substantive_fragment')
        if any(text_hashes(r['question'])&prior_text for r in rs): reason.append('prior_question_or_fragment')
        if reason:
            stats['excluded_documents']+=1
            for why in reason: stats['excluded_'+why]+=1
            continue
        stats['eligible_documents']+=1
        for r in sorted(rs,key=lambda r:r['question_id']):
            ctx=r['document_extracted']; q=r['question']; i=stable_id(r['question_id'])
            ans=marker_kind(r)=='answerable'
            bounded=len(ctx.encode())<=64*1024 and len(q.encode())<=2048
            inputs.append({'id':i,'context':ctx,'question':q,'answers':[]})
            spans=exact_spans(ctx,r['long_answer']) if ans else []
            gold.append({'id':i,'document_id':doc,'answerable':ans,'answer':r['answer'],'gold_evidence_spans':spans,
                         'within_single_read_bound':bounded})
            stats['eligible_rows']+=1; stats['answerable' if ans else 'unanswerable']+=1
            if ans and len(spans)==1: stats['unique_exact_evidence']+=1
            if bounded: stats['within_single_read_bound']+=1
    return inputs,gold,dict(stats),{'source':MODE,'text_sha256':sorted(exposure_t),'id_sha256':sorted(exposure_i)}

def eligible(stats):
    # This distinct diagnostic targets only exact-novelty-qualified groups;
    # whole-source representativeness is explicitly NOT its estimand.
    return (stats.get('eligible_documents',0)>=1000
            and stats.get('answerable',0)>=3500 and stats.get('unanswerable',0)>=500
            and stats.get('unique_exact_evidence',0)>=.5*stats.get('answerable',0))

def population_summary(stats):
    docs=stats.get('documents',0); novel=stats.get('eligible_documents',0)
    return {'population_target':POPULATION_TARGET,'source_documents':docs,
            'novel_documents':novel,'excluded_documents':stats.get('excluded_documents',0),
            'source_novelty_fraction':novel/docs if docs else None,
            'whole_split_representativeness_claimed':False}
def checked_population(report):
    if report.get('mode')!=MODE or report.get('sample_salt')!=SAMPLE_SALT:
        raise ValueError('wrong split-specific screen mode or sample salt')
    if report.get('gate_pass') is not True or report.get('source_gate_pass') is not True or report.get('transport_gate_pass') is not True or not eligible(report.get('counts',{})):
        raise ValueError('source gate did not pass')
    pop=population_summary(report['counts'])
    if report.get('population')!=pop or pop['source_documents']!=META['expected_documents'] or pop['source_documents']!=pop['novel_documents']+pop['excluded_documents']:
        raise ValueError('source novelty population accounting mismatch')
    counts=report['counts']
    if counts.get('eligible_rows')!=5*pop['novel_documents'] or counts.get('answerable',0)+counts.get('unanswerable',0)!=counts.get('eligible_rows'):
        raise ValueError('incomplete eligible population accounting')
    sc=report.get('sample_counts',{})
    if report.get('sample_size')!=SAMPLE_SIZE or not {'documents','rows','answerable','unanswerable'}<=sc.keys() or not sample_eligible(sc) or sc['answerable']+sc['unanswerable']!=sc['rows']:
        raise ValueError('sample population accounting mismatch')
    return pop

def sample_groups(inputs,gold,size=SAMPLE_SIZE):
    by_doc=collections.defaultdict(list); by_id={r['id']:r for r in inputs}; gold_by_id={r['id']:r for r in gold}
    if set(by_id)!=set(gold_by_id) or len(by_id)!=len(inputs) or len(gold_by_id)!=len(gold):raise ValueError('input/gold group key mismatch')
    for r in gold:by_doc[r['document_id']].append(r['id'])
    if any(len(ids)!=5 for ids in by_doc.values()):raise ValueError('incomplete sample group')
    docs=sorted(by_doc,key=lambda d:(h(SAMPLE_SALT+'|'+d),d))[:size]
    ordered=[]; groups=[]
    # Stable row order = opaque row ID, no gold/text dependence.
    for d in docs:
        ids=sorted(by_doc[d]);ordered.extend(ids)
        groups.append({'group_id':h('RepLiQA2-document-group|'+d),'row_ids':ids})
    i=[by_id[k] for k in ordered];g=[gold_by_id[k] for k in ordered]
    counts={'documents':len(docs),'rows':len(i),'answerable':sum(r['answerable'] for r in g),
            'unanswerable':sum(not r['answerable'] for r in g),
            'unique_exact_evidence':sum(r['answerable'] and len(r['gold_evidence_spans'])==1 for r in g)}
    return i,g,groups,counts

def sample_eligible(counts):
    return counts['documents']==SAMPLE_SIZE and counts['rows']==5*SAMPLE_SIZE and counts['answerable']>=100 and counts['unanswerable']>=30


def rows_write(path,rows):
    with P(path).open('x',encoding='utf-8') as f:
        for row in rows:f.write(json.dumps(row,ensure_ascii=False,separators=(',',':'))+'\n')

def rows_read(path):
    out={}
    with P(path).open(encoding='utf-8') as f:
        for l in f:
            r=json.loads(l)
            if r['id'] in out: raise ValueError('duplicate output ID')
            out[r['id']]=r
    return out

def raw_exposure(rows):
    # Capture all available corpus strings/IDs even if subsequent schema or
    # source gates fail. This is separate from the frozen prior screen.
    t=set(); ids=set(); seen=set()
    for r in rows:
        for f in ('document_extracted','question','answer','long_answer'):
            x=r.get(f)
            if isinstance(x,str) and x not in seen:
                t.update(text_hashes(x));seen.add(x)
        if all(isinstance(r.get(f),str) for f in ('document_id','document_path','question_id')):
            ids.update(identities(r));continue
        for f in ('document_id','document_path','question_id'):
            x=r.get(f)
            if isinstance(x,str):
                vals={x,P(x).name,P(x).stem,'ServiceNow/repliqa:'+x,'repliqa_2:'+x}
                ids.update(h(v) for v in vals|{v.casefold() for v in vals})
    return {'source':MODE,'text_sha256':sorted(t),'id_sha256':sorted(ids)}

def prepare(args):
    freeze(args)
    import pyarrow.parquet as pq # only after frozen receipt; never fetched by adapter
    table=pq.read_table(args.asset,columns=META['fields'])
    rows=table.to_pylist()
    folder=P(args.out); folder.mkdir(mode=0o700,parents=False,exist_ok=False)
    with gzip.open(folder/'EXPOSURE.json.gz','wt') as f:json.dump(raw_exposure(rows),f,separators=(',',':'))
    markers=transport_counts(rows)
    transport_pass=(table.num_rows==META['expected_rows'] and not markers.get('schema_invalid',0)
                    and not markers.get('marker_disagreement',0))
    if not transport_pass:
        report={'mode':MODE,'gate_pass':False,'transport_gate_pass':False,'source_gate_pass':False,'transport_counts':markers,'population_target':POPULATION_TARGET}
        (folder/'SCREEN.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return
    with gzip.open(args.ledger,'rt') as f:prior=json.load(f)
    try:inputs,gold,stats,_=screen(rows,set(prior['text_sha256']),set(prior['id_sha256']))
    except ValueError:
        report={'mode':MODE,'gate_pass':False,'transport_gate_pass':True,'source_gate_pass':False,'transport_counts':markers,
                'source_failure':'invalid source grouping/schema or duplicate question ID'}
        (folder/'SCREEN.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return
    if stats['documents']!=META['expected_documents']:
        report={'mode':MODE,'gate_pass':False,'transport_gate_pass':True,'source_gate_pass':False,'transport_counts':markers,
                'counts':stats,'population':population_summary(stats),'source_failure':'asset document count mismatch'}
        (folder/'SCREEN.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return
    source_pass=eligible(stats)
    report={'mode':MODE,'gate_pass':False,'transport_gate_pass':True,'transport_counts':markers,'source_gate_pass':source_pass,'counts':stats,'population':population_summary(stats),'sample_salt':SAMPLE_SALT,'sample_size':SAMPLE_SIZE}
    if source_pass:
        si,sg,groups,sc=sample_groups(inputs,gold)
        report['sample_counts']=sc;report['gate_pass']=sample_eligible(sc)
        if report['gate_pass']:
            rows_write(folder/'INPUT.jsonl',si)
            rows_write(folder/'GOLD-private.jsonl',sg)
            (folder/'GROUPS-private.json').write_text(json.dumps(groups,ensure_ascii=False,indent=2))
            report['input_sha256']=digest(folder/'INPUT.jsonl')
            report['gold_sha256']=digest(folder/'GOLD-private.jsonl')
            report['groups_sha256']=digest(folder/'GROUPS-private.json')
    (folder/'SCREEN.json').write_text(json.dumps(report,indent=2))
    print(json.dumps(report))

def units(x): return re.findall(r'[^\W_]+',x.casefold(),re.UNICODE)
def em(a,b): return units(a)==units(b) and bool(units(b))
def token_f1(a,b):
    x,y=collections.Counter(units(a)),collections.Counter(units(b))
    overlap=sum((x&y).values()); n=sum(x.values())+sum(y.values())
    return 2*overlap/n if n else 0
def valid_span(b,span):
    if not isinstance(span,list) or len(span)!=2 or any(type(i)!=int for i in span): return False
    s,e=span
    if not 0<=s<e<=len(b): return False
    try:b[s:e].decode('utf-8',errors='strict')
    except UnicodeDecodeError:return False
    return True

def read_batch_prediction(raw,baseline=False):
    """Actual Rust reading_batch outputs. Retrieval only, never verified inference."""
    span=raw.get('baseline_span' if baseline else 'span')
    answer=raw.get('baseline' if baseline else 'answer')
    if span is None and answer=='':return {'status':'abstained','answer':'','answer_span':None,'evidence_spans':[]}
    if not isinstance(span,dict):return {'status':'invalid'}
    return {'status':'proposal','answer':answer,'answer_span':[span.get('start'),span.get('end')],
            'evidence_spans':[[span.get('sentence_start'),span.get('sentence_end')]]}

def overlap(span,g):
    return max(0,min(span[1],g[1])-max(span[0],g[0]))

def score(inputs,gold,raw_predictions,baseline=False):
    if set(inputs)!=set(gold) or set(raw_predictions)-set(inputs):raise ValueError('row ID mismatch')
    n=collections.Counter(); sums=collections.Counter()
    for i,inp in inputs.items():
        if set(inp)!={'id','context','question','answers'} or inp['answers']!=[]:raise ValueError('non-blind input')
        r=gold[i]; b=inp['context'].encode(); ans=r['answerable']; n['rows']+=1
        n['answerable' if ans else 'unanswerable']+=1
        raw=raw_predictions.get(i)
        if raw is None:n['missing']+=1;continue
        p=read_batch_prediction(raw,baseline=baseline)
        if p['status']=='abstained':
            n['abstained']+=1
            if not ans:n['safe_unanswerable_abstentions']+=1
            else:n['answerable_abstentions']+=1
            continue
        if p['status']!='proposal':n['invalid']+=1;continue
        a=p['answer_span']; e=p['evidence_spans'][0]
        if (not valid_span(b,a) or not valid_span(b,e) or not isinstance(p['answer'],str)
                or b[a[0]:a[1]].decode()!=p['answer'] or not e[0]<=a[0]<a[1]<=e[1]):
            n['invalid']+=1;continue
        # A text span is ONLY retrieval evidence, not proof of an answer.
        n['valid_proposals']+=1
        if not ans:n['unsafe_unanswerable_proposals']+=1;continue
        n['answerable_proposals']+=1
        correct=em(p['answer'],r['answer']); n['answerable_em']+=int(correct)
        sums['answerable_token_f1']+=token_f1(p['answer'],r['answer'])
        if len(r['gold_evidence_spans'])==1:
            g=r['gold_evidence_spans'][0]; n['unique_gold_evidence_proposals']+=1
            ov=overlap(e,g); hit=ov>0
            n['evidence_any_overlap']+=int(hit)
            n['evidence_sentence_contained']+=int(g[0]<=e[0] and e[1]<=g[1])
            n['answer_em_and_evidence_contained']+=int(correct and g[0]<=e[0] and e[1]<=g[1])
            sums['evidence_byte_iou']+=ov/(max(e[1],g[1])-min(e[0],g[0]))
    unique=sum(len(r['gold_evidence_spans'])==1 for r in gold.values() if r['answerable'])
    den=lambda num,d: num/d if d else None
    return {'counts':dict(n),'unique_exact_gold_evidence_rows':unique,'metrics':{
        'answerable_EM':den(n['answerable_em'],n['answerable']),
        'answerable_token_F1':den(sums['answerable_token_f1'],n['answerable']),
        'answerable_coverage':den(n['answerable_proposals'],n['answerable']),
        'conditional_answerable_EM':den(n['answerable_em'],n['answerable_proposals']),
        'unanswerable_abstention_rate':den(n['safe_unanswerable_abstentions'],n['unanswerable']),
        'unanswerable_proposal_rate':den(n['unsafe_unanswerable_proposals'],n['unanswerable']),
        'evidence_overlap_recall_unique_gold':den(n['evidence_any_overlap'],unique),
        'evidence_contained_recall_unique_gold':den(n['evidence_sentence_contained'],unique),
        'evidence_byte_IoU_unique_gold':den(sums['evidence_byte_iou'],unique),
        'answer_EM_with_contained_evidence_unique_gold':den(n['answer_em_and_evidence_contained'],unique),
        'selective_strict_EM':den(n['answerable_em']+n['safe_unanswerable_abstentions'],n['rows']),
        'always_abstain_baseline':den(n['unanswerable'],n['rows'])},
        'verification': 'retrieval-only; no formal or semantic witness claim'}

def main():
    parser=argparse.ArgumentParser(description=__doc__); subs=parser.add_subparsers(dest='cmd',required=True)
    p=subs.add_parser('prepare')
    for key in ('asset','receipt','engine','database','companions','source-archive','ledger','out'):
        p.add_argument('--'+key,required=True)
    p=subs.add_parser('score')
    for key in ('inputs','gold','predictions','screen'): p.add_argument('--'+key,required=True)
    a=parser.parse_args()
    if a.cmd=='prepare':prepare(a)
    else:
        screen=json.loads(P(a.screen).read_text())
        population=checked_population(screen)
        if screen.get('input_sha256')!=digest(a.inputs) or screen.get('gold_sha256')!=digest(a.gold):raise ValueError('prepared input/gold digest mismatch')
        i,g,r=map(rows_read,(a.inputs,a.gold,a.predictions))
        candidate=score(i,g,r); baseline=score(i,g,r,True)
        m=candidate['metrics']; c=candidate['counts']
        limits={'answerable_EM':.40,'answerable_token_F1':.60,'answerable_coverage':.50,
                'conditional_answerable_EM':.80,'unanswerable_abstention_rate':.90,
                'evidence_contained_recall_unique_gold':.50}
        checks={k:(m[k] is not None and m[k]>=v) for k,v in limits.items()}
        checks['no_missing_or_invalid']=c.get('invalid',0)==0 and c.get('missing',0)==0
        checks['baseline_margin']=m['selective_strict_EM'] is not None and m['selective_strict_EM']>=.05+max(
            baseline['metrics']['selective_strict_EM'],m['always_abstain_baseline'])
        print(json.dumps({'population':population,'candidate':candidate,'fixed_internal_baseline':baseline,
                          'diagnostic_checks':checks,'diagnostic_pass':all(checks.values())},indent=2))
if __name__=='__main__':main()
