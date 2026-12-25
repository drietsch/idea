#!/usr/bin/env python3
"""Frozen-source prospective synthetic custodian. NEVER run before durable freeze.
No engine imports, calls, labels, policy tables, or target selection by prediction.
Only independently authored event/role constructions and exact byte spans.
"""
import argparse, collections, gzip, hashlib, json, os, pathlib, re
from window_gate import canon,sha,textsha,filehash,atomic,load,need,plan,validate_cases,SCHEMA,STRATA,gold_keys
P=pathlib.Path
SCHEMA_GENERATOR='a9k-prospective-local-witness-generator-v1'
VERBS=(('followed','follow'),('greeted','greet'),('visited','visit'),('called','call'),('thanked','thank'),('warned','warn'),('watched','watch'),('found','find'),('pushed','push'),('escorted','escort'))
NOUNS=('sailor','baker','nurse','pilot','artist','farmer','guide','guard','teacher','singer')
# Explicit exclusion of all known authored A9k name and predicate lineages.
DEV_NAMES=frozenset('ári seli runi mavó miro tavi yeli kóvi nivo fari líro zeni évi nóri pála pela oli véna hula néva télin mivaro oril'.split())
DEV_PREDICATES=frozenset(('help','helped'))
SEPARATOR='.'*33 # inert nonlinguistic block; deliberately withheld, never an answer
BYTE_BARRIER='~'*16385
# Five variants in identity/resource stratum, repeated once per template family group.
RESOURCE_VARIANTS=('duplicate-offset','repeat-in-window','utf8-offset','withheld-valid','cross-only')
PLANNED_PER_STRATUM=50; GROUP_SIZE=5; MIN_PER_STRATUM=40

def norm(s):return ''.join(c for c in s.casefold() if c.isalnum())
def normhash(s):return textsha(norm(s))
def drand(seed,label):return hashlib.sha256(seed+b'\0'+label.encode()).digest()
def ordered(seed,label,values):return sorted(values,key=lambda v:(drand(seed,label+'\0'+str(v)),str(v)))
def choice(seed,label,values):return ordered(seed,label,values)[0]

def invented_name(seed,tag,accent=False):
    b=drand(seed,'name:'+tag); consonants='bcdfghjklmnprstvwxz'; vowels='aeiou'
    # Four syllables; fresh names do not encode target attribute or truth.
    raw=''.join(consonants[b[2*i]%len(consonants)]+vowels[b[2*i+1]%5] for i in range(4)).capitalize()
    if accent: raw=raw[:1]+{'a':'á','e':'é','i':'í','o':'ó','u':'ú'}[raw[1]]+raw[2:]
    return raw

def local_span(start,text):return {'start_byte':start,'end_byte':start+len(text.encode()),'text':text}
class TextBuilder:
    def __init__(self):self.parts=[];self.n=0;self.gold=[];self.meaningful=[]
    def block(self,s):
        if self.parts:self.n+=2
        start=self.n;self.parts.append(s);self.n+=len(s.encode());return start
    def gap(self,byte=False):self.block(BYTE_BARRIER if byte else SEPARATOR)
    def event(self,agent,past,lemma,theme,valid=False,extra_suffix=''):
        sent=f'{agent} {past} {theme}.';start=self.block(sent+extra_suffix);self.meaningful.append(sent)
        if valid:self.gold.append(self.event_annotation(start,agent,past,lemma,theme))
        return sent
    @staticmethod
    def event_annotation(start,agent,past,lemma,theme):
        sent=f'{agent} {past} {theme}.';pred=start+len(agent.encode())+1;obj=pred+len(past.encode())+1
        a,t=local_span(start,agent),local_span(obj,theme)
        return {'answer':a,'whole':local_span(start,sent),'predicate_span':local_span(pred,past),'predicate':lemma,'answer_role':'agent','roles':{'agent':a,'theme':t}}
    def duplicate_event(self,agent,past,lemma,theme,separate):
        sent=self.event(agent,past,lemma,theme,True)
        if separate:self.gap();self.event(agent,past,lemma,theme,True)
        else:
            # Replace last block by two adjacent complete sentences. Record the
            # second exact occurrence by construction, not a string search.
            self.parts[-1]+=' '+sent;start=self.n+1;self.n+=1+len(sent.encode());self.gold.append(self.event_annotation(start,agent,past,lemma,theme));self.meaningful.append(sent)
    def text(self):return '\n\n'.join(self.parts)

def construct_case(seed,stratum,group,rep,pair):
    past,lemma,noun=pair;need(lemma not in DEV_PREDICATES,'dev predicate lineage overlap')
    tag=f'{stratum}:{group}:{rep}:{lemma}:{noun}'; names=[invented_name(seed,tag+':'+str(i),accent=(stratum=='identity_resource' and rep==2) or i%7==6) for i in range(20)]
    theme='a '+noun; lineage=f'a9k-event-v1/{stratum}/{lemma}/{noun}/agent-wh'
    cid='a9k-synthetic-'+drand(seed,'case-id:'+tag).hex()[:24];b=TextBuilder();q=f'Who {past} {theme}?'
    def wrong_object(i):return 'a '+choice(seed,tag+':wrong-object:'+str(i),[n for n in NOUNS if n!=noun])
    def unrelated(i):
        v,lem=choice(seed,tag+':wrong-predicate:'+str(i),[x for x in VERBS if x[1]!=lemma]);b.event(names[i],v,lem,wrong_object(i))
    def decoy(i,kind):
        if kind=='role': b.event(theme.capitalize(),past,lemma,names[i])
        elif kind=='negated':
            s=f'{names[i]} did not {lemma} {theme}.';b.block(s);b.meaningful.append(s)
        elif kind=='reported':
            s=f'{names[i]} reported that {names[19]} {past} {theme}.';b.block(s);b.meaningful.append(s)
        elif kind=='planned':
            s=f'{names[i]} planned to {lemma} {theme}.';b.block(s);b.meaningful.append(s)
        else:b.event(names[i],past,lemma,wrong_object(i))
    if stratum in ('ordinary','late','decoy','no_witness'):
        compact=stratum=='ordinary' and rep==4
        n=3 if compact else (10 if rep%2==0 else 12)
        valid_i=choice(seed,tag+':valid-index',range(0,min(8,n)) if stratum=='ordinary' else range(8,n))
        # Every eligible window is a short, single-period event block. The
        # 33-period inert delimiter forces immutable disjoint windows without
        # huge padding or a period-band shift from the learned short window.
        for i in range(n):
            if i and not compact:b.gap()
            if i==valid_i and stratum!='no_witness':b.event(names[i],past,lemma,theme,True)
            elif stratum=='decoy':decoy(i,('role','reported','negated','planned','other')[i%5])
            elif stratum=='no_witness':
                if rep==4: # no source establishes named reference in question
                    unrelated(i);q=f'Who {past} {names[18]}?'
                else:decoy(i,('role','negated','reported','planned')[rep])
            elif i%3==0:b.event(names[i],past,lemma,wrong_object(i))
            else:unrelated(i)
    else:
        variant=RESOURCE_VARIANTS[rep]
        if variant=='duplicate-offset':b.duplicate_event(names[0],past,lemma,theme,True);b.gap();unrelated(2)
        elif variant=='repeat-in-window':b.duplicate_event(names[0],past,lemma,theme,False);b.gap();unrelated(2)
        elif variant=='utf8-offset':
            for i in range(10):
                if i:b.gap(byte=i==2)
                if i in (1,9):b.event(names[i],past,lemma,theme,True)
                else:unrelated(i)
        elif variant=='withheld-valid':b.event(names[0],past,lemma,theme,True,extra_suffix=' '+'.'*32);unrelated(1);b.gap();b.event(names[2],past,lemma,theme,True)
        elif variant=='cross-only':
            b.block(f'{names[0]} {past}');b.meaningful.append(f'{names[0]} {past}');b.gap();b.block(theme+'.');b.gap();unrelated(2)
    case={'id':cid,'stratum':stratum,'lineage':lineage,'passage':b.text(),'question':q,'gold':b.gold}
    wins,withheld=plan(case['passage']);need(len(wins)>=1 and len(wins)<=12 and len(case['passage'].encode())<=262144,'construction plan mismatch')
    if stratum!='identity_resource':need((len(wins)==1 and not withheld) if compact else (len(wins)==n and len(withheld)==n-1),'normal disjoint-window scaffold mismatch')
    gold_keys(case,wins)
    # Meaningful text hashes, no exclusion for inert separators alone. Exact
    # passage/question, normalized combined source, every meaningful sentence,
    # role name and template signature are all screened. All source/offset IDs.
    meaningful=[case['passage'],q,case['passage']+'\0'+q,lineage,*b.meaningful]
    text={normhash(x) for x in meaningful}; ids={textsha(x) for x in (cid,lineage,*[w['window_id'] for w in wins])}
    names_used={norm(x) for x in names if x in case['passage'] or x in q}; text|={normhash(x) for x in names_used}
    # Intra-document duplicates intentional; same name across distinct cases
    # is screened separately at the whole-family level.
    return case,text,ids,names_used

def scan_hash_ledger(path,wanted_text,wanted_id):
    # Streaming lookup: don't materialize 10+ million old hashes or old cases.
    wanted={'text_sha256':wanted_text,'id_sha256':wanted_id};hits={'text_sha256':set(),'id_sha256':set()};found=set();active=None;buf=b''
    startpat=re.compile(rb'"(text_sha256|id_sha256)"\s*:\s*\[');hashpat=re.compile(rb'"([0-9a-f]{64})"')
    op=gzip.open if str(path).endswith('.gz') else open
    with op(path,'rb') as f:
        while True:
            chunk=f.read(1024*1024)
            if not chunk:break
            buf+=chunk
            while True:
                if active is None:
                    m=startpat.search(buf)
                    if not m:buf=buf[-128:];break
                    active=m[1].decode();need(active not in found,'duplicate ledger array');found.add(active);buf=buf[m.end():]
                end=buf.find(b']')
                if end>=0:
                    part,buf=buf[:end],buf[end+1:]
                    hits[active].update(h.decode() for h in hashpat.findall(part) if h.decode() in wanted[active]);active=None;continue
                # retain incomplete quoted hash spanning chunk. Find last quote
                # before tail; process only fully closed quoted values, do not
                # discard partial tokens.
                matches=list(hashpat.finditer(buf));cut=matches[-1].end() if matches else 0
                if cut:
                    hits[active].update(m[1].decode() for m in matches if m[1].decode() in wanted[active]);buf=buf[cut:]
                need(len(buf)<1024*1024+256,'ledger format not bounded hash array');break
    need(found==set(wanted) and active is None,'ledger missing/incomplete hash arrays');return hits

def generate(args):
    f=load(args.freeze);seed=P(args.seed).read_bytes();need(len(seed)==32,'exactly one 32-byte root-provisioned postfreeze seed required')
    need(f['schema']=='a9k-exact-freeze-v1' and f['generator_sha256']==filehash(__file__) and f['exposure_ledger_sha256']==filehash(args.ledger) and f['evaluator_sha256']==filehash(P(__file__).with_name('window_gate.py')) and f['published_freeze_id'] and f['candidate_library_id'],'freeze/ledger/generator binding')
    need(f['prospective_amendment_sha256']==filehash(P(__file__).with_name('PROSPECTIVE-AMENDMENT.md')) and f['parallel_executor_sha256']==filehash(P(__file__).with_name('parallel_gate.py')),'freeze amendment/executor binding')
    out=P(args.output);need(out.name==f['population_output_name'],'one-shot frozen output directory name mismatch');out.mkdir(parents=True,exist_ok=True);start=out/'GENERATION-STARTED.json';need(not start.exists() and not (out/'population.json').exists(),'one-shot generation already started; no reseed or replacement')
    atomic(start,{'freeze_sha256':filehash(args.freeze),'seed_sha256':sha(seed),'generator_sha256':filehash(__file__)})
    pairs=[(past,lemma,noun) for past,lemma in VERBS for noun in NOUNS]
    pairs=ordered(seed,'fixed-pair-allocation',pairs)[:50];groups=[];all_text=set();all_ids=set();name_groups=collections.defaultdict(set);hash_groups=collections.defaultdict(set)
    for si,stratum in enumerate(STRATA):
        for group in range(10):
            pair=pairs[si*10+group];rows=[];texts=set();ids=set();names=set();duplicate_names=False
            for rep in range(GROUP_SIZE):
                c,t,i,n=construct_case(seed,stratum,group,rep,pair);duplicate_names|=bool(names&n);rows.append(c);texts|=t;ids|=i;names|=n
            line=rows[0]['lineage'];groups.append((line,stratum,rows,texts,ids,names,duplicate_names));all_text|=texts;all_ids|=ids
            for n in names:name_groups[n].add(line)
            for h in texts:hash_groups[('text',h)].add(line)
            for h in ids:hash_groups[('id',h)].add(line)
            prefix_text=set(all_text)
            for _line,_stratum,_rows,_texts,_ids,_names,_dup in groups:
                for c in _rows:prefix_text.add(normhash(canon(c['gold']).decode()));prefix_text|={normhash(s) for s in c['passage'].split('\n\n')}
            atomic(out/'constructed-exposure-prefix.json',{'source_sha256':filehash(__file__),'text_sha256':sorted(prefix_text),'id_sha256':sorted(all_ids),'constructed_groups':len(groups),'scope':'all completed constructed groups; terminal failure also preserves these hashes'})
    hits=scan_hash_ledger(args.ledger,all_text,all_ids)
    cross_conflict={line for owners in hash_groups.values() if len(owners)>1 for line in owners}|{line for owners in name_groups.values() if len(owners)>1 for line in owners}
    kept=[];eligibility=[];counts=collections.Counter();delta_text=set();delta_id=set()
    for line,stratum,rows,texts,ids,names,dup in groups:
        reasons=[]
        if texts&hits['text_sha256']:reasons.append('prefreeze_text_hash_overlap')
        if ids&hits['id_sha256']:reasons.append('prefreeze_id_hash_overlap')
        if names&{norm(n) for n in DEV_NAMES}:reasons.append('authored_dev_name_overlap')
        if dup or line in cross_conflict:reasons.append('cross_case_family_or_name_overlap')
        eligibility.append({'lineage_sha256':textsha(line),'stratum':stratum,'planned_cases':len(rows),'eligible':not reasons,'reasons':reasons})
        # Exposure includes ALL constructed groups, even excluded, as future
        # generators must not call them unseen again. Inert scaffold included.
        delta_text|=texts;delta_id|=ids
        for c in rows:delta_text.add(normhash(canon(c['gold']).decode()));delta_text|={normhash(s) for s in c['passage'].split('\n\n')}
        if not reasons:kept.extend(rows);counts[stratum]+=len(rows)
    atomic(out/'eligibility.json',{'schema':SCHEMA_GENERATOR,'planned':250,'eligible':len(kept),'counts':dict(counts),'groups':eligibility,'no_replacements':True})
    atomic(out/'target-exposure.json',{'source_sha256':filehash(__file__),'text_sha256':sorted(delta_text),'id_sha256':sorted(delta_id),'scope':'all constructed groups, including excluded'})
    need(all(counts[s]>=MIN_PER_STRATUM for s in STRATA),'eligibility minimum failed; generation terminal, no reseed')
    # Stable seed order interleaves strata/group cases; no output data available.
    kept.sort(key=lambda c:(drand(seed,'case-order:'+c['id']),c['id']));pop={'schema':SCHEMA,'designation':'independent-prospective','generator_schema':SCHEMA_GENERATOR,'freeze_sha256':filehash(args.freeze),'seed_sha256':sha(seed),'cases':kept}
    pop.update(eligibility_sha256=filehash(out/'eligibility.json'),target_exposure_sha256=filehash(out/'target-exposure.json'),generation_started_sha256=filehash(start))
    validate_cases(pop,False);atomic(out/'population.json',pop);print(json.dumps({'planned':250,'eligible':len(kept),'counts':dict(counts),'population_sha256':filehash(out/'population.json'),'exposure_sha256':filehash(out/'target-exposure.json')}))

def main():
    p=argparse.ArgumentParser();p.add_argument('--freeze',required=True);p.add_argument('--seed',required=True);p.add_argument('--ledger',required=True);p.add_argument('--output',required=True);generate(p.parse_args())
if __name__=='__main__':main()
