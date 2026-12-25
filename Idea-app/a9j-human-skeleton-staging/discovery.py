#!/usr/bin/env python3
"""Prior-exposed NLVR train-only label-blind skeleton discovery.
Separate custodian extraction and analysis. No truth/label/eval fields read by analysis."""
import argparse,collections,hashlib,json,pathlib,re,zipfile
P=pathlib.Path
HERE=P(__file__).parent
ROOT=HERE.parent.parent
MODE='IDEA-A9J-NLVR-TRAIN-SKELETON-DISCOVERY-v1'
SOURCE=ROOT/'Phase40-preflight/train.json'
SOURCE_SHA='4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2'
SOURCE_BYTES=10_434_205
LICENSE=ROOT/'Phase40-preflight/LICENSE-source.md'
LICENSE_SHA='2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf'
PRIOR_INTAKE=ROOT/'Idea-app/a9j-human-intake-private/INTAKE-SUMMARY.json'
PRIOR_INTAKE_SHA='f2da29afcfbb521929619ed038b68e99af4f4440ee6817a0ddcd9d044898f58f'
PRIOR_ARCHIVE=ROOT/'IDEA-A9J-NLVR-TRAIN-blind-intake-result-private.zip'
PRIOR_ARCHIVE_SHA='a3a776447a51be95aad85c60b19dfbe7cc1daef373e652997a44172b5a735de8'
COUNT=12410
TOKEN=re.compile(r'\w+|[^\w\s]',re.UNICODE)
ID=re.compile(r'^[0-9]+-[0-3]$')
SHAPE_SING={'circle','square','triangle'}
SHAPE_PLUR={x+'s' for x in SHAPE_SING}
COLORS={'black','yellow','blue'}
SIZE_WORDS={'small','medium','large'}
NUMBER_WORDS={'zero','one','two','three','four','five','six','seven','eight','nine','ten','eleven','twelve',
              'thirteen','fourteen','fifteen','sixteen','seventeen','eighteen','nineteen','twenty'}
TOP=40

def req(ok,msg):
    if not ok:raise ValueError(msg)
def h(x):return hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
def digest(p):
    d=hashlib.sha256()
    with P(p).open('rb') as f:
        for b in iter(lambda:f.read(1<<20),b''):d.update(b)
    return d.hexdigest()
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def write_json(p,x):
    with P(p).open('x',encoding='utf-8') as f:json.dump(x,f,ensure_ascii=False,indent=2);f.write('\n')
def norm(s):return {h(''.join(s.casefold().split())),h(''.join(c for c in s.casefold() if c.isalnum()))}
def tokens(text):return tuple(m.group(0) for m in TOKEN.finditer(text))
def skeleton(text):
    out=[]
    for token in tokens(text):
        t=token.casefold()
        if t in SHAPE_SING:out.append('<SHAPE:sing>')
        elif t in SHAPE_PLUR:out.append('<SHAPE:plur>')
        elif t in COLORS:out.append('<COLOR>')
        elif t in SIZE_WORDS:out.append('<SIZE>')
        elif re.fullmatch(r'[0-9]+',t):out.append('<NUM:digit>')
        elif t in NUMBER_WORDS:out.append('<NUM:word>')
        else:out.append(token)  # all nondeclared tokens preserve exact raw form/case
    return tuple(out)
def collect(rows):
    groups=collections.defaultdict(lambda:{'rows':0,'raw_sentences':set(),'presentations':set(),'pairs':set()})
    seen=set();all_presentations=set();all_text=set();placeholder_counts=collections.Counter();token_counts=collections.Counter()
    for r in rows:
        req(set(r)=={'identifier','presentation_group','sentence'},'stream is not sanitized text-only')
        i,g,text=r['identifier'],r['presentation_group'],r['sentence']
        req(isinstance(i,str) and ID.fullmatch(i) is not None and i not in seen and g==i.split('-',1)[0] and isinstance(text,str),'bad source text-only identity')
        seen.add(i);all_presentations.add(g);exact=h(text);all_text.add(exact)
        sk=skeleton(text);a=groups[sk];a['rows']+=1;a['raw_sentences'].add(exact);a['presentations'].add(g);a['pairs'].add((exact,g))
        token_counts[len(sk)]+=1
        for t in sk:
            if t.startswith('<') and t.endswith('>'):placeholder_counts[t]+=1
    ranked=[]
    for sk,a in groups.items():
        ranked.append({'skeleton':list(sk),'skeleton_sha256':h(canon(sk)),'rows':a['rows'],
            'distinct_exact_sentences':len(a['raw_sentences']),'distinct_presentations':len(a['presentations']),
            'distinct_sentence_presentation_pairs':len(a['pairs']),
            'has_declared_placeholder':any(t.startswith('<') and t.endswith('>') for t in sk)})
    ranked.sort(key=lambda x:(-x['distinct_presentations'],-x['distinct_exact_sentences'],-x['rows'],x['skeleton_sha256']))
    return {'rows':len(seen),'distinct_presentations':len(all_presentations),'distinct_exact_sentences':len(all_text),
            'distinct_skeletons':len(ranked),'placeholder_occurrences':dict(placeholder_counts),
            'token_length_histogram':dict(sorted(token_counts.items()))},ranked

def frozen(args):
    r=json.loads(P(args.receipt).read_text());req(r['mode']==MODE and r['discovery_authorized'] is True and r['durable_file_id'] and r['durable_library_file_id'],'missing durable discovery freeze')
    req(digest(args.archive)==r['archive_sha256'],'discovery archive mismatch')
    with zipfile.ZipFile(args.archive)as z:
        raw=z.read('FREEZE-RECORD.json');req(h(raw)==r['freeze_record_sha256'],'freeze record mismatch');f=json.loads(raw)
    for k,path in {'script_sha256':__file__,'test_sha256':HERE/'test_authored.py','protocol_sha256':HERE/'PROTOCOL.md','prior_intake_summary_sha256':PRIOR_INTAKE,'prior_blind_intake_archive_sha256':PRIOR_ARCHIVE,'license_sha256':LICENSE}.items():req(f[k]==digest(path),'frozen bytes mismatch '+k)
    req(f['source_sha256']==SOURCE_SHA and f['source_bytes']==SOURCE_BYTES and digest(LICENSE)==LICENSE_SHA and digest(PRIOR_INTAKE)==PRIOR_INTAKE_SHA and digest(PRIOR_ARCHIVE)==PRIOR_ARCHIVE_SHA,'source/previous intake mismatch')
    return f

def sanitize(args):
    frozen(args)
    req(SOURCE.resolve()==(ROOT.resolve()/'Phase40-preflight/train.json') and not SOURCE.is_symlink() and SOURCE.stat().st_size==SOURCE_BYTES and digest(SOURCE)==SOURCE_SHA,'train source bytes/path mismatch')
    out=P(args.out);out.mkdir(mode=0o700,parents=False,exist_ok=False)
    seen=set();groups=set();path=out/'TRAIN-SENTENCES-private.jsonl'
    with SOURCE.open(encoding='utf-8') as f,path.open('x',encoding='utf-8') as target:
        for line in f:
            # Custodian extracts only exact text and identifier. The source
            # json decoder inevitably reads the record, but no label/evals
            # access, inspection, selection or output occurs.
            x=json.loads(line);i=x['identifier'];text=x['sentence']
            req(isinstance(i,str) and ID.fullmatch(i) and i not in seen and isinstance(text,str),'invalid exact source identity')
            seen.add(i);g=i.split('-',1)[0];groups.add(g);target.write(canon({'identifier':i,'presentation_group':g,'sentence':text})+'\n')
    os.chmod(path,0o600);req(len(seen)==COUNT and len(groups)==3163,'source count/group mismatch')
    r={'mode':MODE,'rows':len(seen),'presentations':len(groups),'source_sha256':SOURCE_SHA,'stream_sha256':digest(path),'freeze_receipt_sha256':digest(args.receipt),'label_or_judgment_fields':False,'label_values_inspected':False}
    write_json(out/'SANITIZED-RECEIPT.json',r);print(json.dumps(r))

def analyze(args):
    frozen(args)
    r=json.loads(P(args.stream_receipt).read_text());req(r['mode']==MODE and r['rows']==COUNT and r['presentations']==3163 and r['label_or_judgment_fields'] is False and r['stream_sha256']==digest(args.stream) and r['freeze_receipt_sha256']==digest(args.receipt),'sanitized stream receipt mismatch')
    with P(args.stream).open(encoding='utf-8')as f:summary,ranked=collect(json.loads(line)for line in f)
    req(summary['rows']==COUNT and summary['distinct_presentations']==3163,'complete stream required')
    out=P(args.out);out.mkdir(mode=0o700,parents=False,exist_ok=False)
    # Private top skeletons only. No raw examples or raw sentence text emitted.
    write_json(out/'TOP-SKELETONS-private.json',ranked[:TOP])
    write_json(out/'ALL-SKELETONS-private.json',ranked)
    text=set()
    for x in ranked:text.update(norm(' '.join(x['skeleton'])))
    write_json(out/'DERIVED-SKELETON-EXPOSURE.json',{'source':'label-blind derived lexical skeleton metadata; raw historical train exposures unchanged','text_sha256':sorted(text),'id_sha256':[]})
    summary.update({'top_count':TOP,'prior_intake_outcome_preserved':'0/12410 exact eligible, never rescued',
                    'source_sha256':SOURCE_SHA,'stream_sha256':r['stream_sha256'],'label_values_inspected':False,'semantic_judgments_acquired':False,
                    'top_skeleton_sha256':digest(out/'TOP-SKELETONS-private.json'),'all_skeleton_sha256':digest(out/'ALL-SKELETONS-private.json'),
                    'derived_exposure_sha256':digest(out/'DERIVED-SKELETON-EXPOSURE.json')})
    write_json(out/'DISCOVERY-SUMMARY.json',summary);print(json.dumps(summary,indent=2))

if __name__=='__main__':
    a=argparse.ArgumentParser(description=__doc__);subs=a.add_subparsers(dest='cmd',required=True)
    p=subs.add_parser('sanitize')
    for k in ('receipt','archive','out'):p.add_argument('--'+k,required=True)
    p=subs.add_parser('analyze')
    for k in ('receipt','archive','stream','stream-receipt','out'):p.add_argument('--'+k,required=True)
    x=a.parse_args();{'sanitize':sanitize,'analyze':analyze}[x.cmd](x)
