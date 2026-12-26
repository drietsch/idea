#!/usr/bin/env python3
"""Frozen synthetic fixture definitions; all invented lexemes, not corpus snippets."""
from copy import deepcopy
import argparse,json,pathlib
from itertools import combinations
from oracle import canonical,raw_hash,sha,predict

SHAPES=[{'upos':'PRON','xpos':'PRP','feats':{'Case':'Nom'}},{'upos':'VERB','xpos':'VBP','feats':{'VerbForm':'Fin'}},{'upos':'NOUN','xpos':'NN','feats':{'Number':'Sing'}},{'upos':'PUNCT','xpos':'.','feats':{}}]
WORDS=['Zevu','firps','drelum','.']; LEMMAS=['zevu','firp','drelum','.']
BASE=[(0,1,'nsubj'),(2,1,'obj'),(3,1,'punct')]; ALT=[(0,1,'nsubj'),(2,0,'nmod'),(3,1,'punct')]

def tokens():
    out=[];at=0
    for word,lemma,shape in zip(WORDS,LEMMAS,SHAPES):
        r={'lemma':lemma,'shape':deepcopy(shape),'admitted':True};r['id']=sha(r)
        out.append({'surface':word,'start_byte':at,'end_byte':at+len(word.encode()),'readings':[r]});at+=len(word.encode())+1
    return out

def port(c,h,rel,other):
    return {'state':'open','relation':rel,'endpoint_shape':deepcopy(SHAPES[other]),'child_before_head':c<h,'adjacent':abs(c-h)==1}

def fragment(edges,selected,root=1,reusable=True):
    selected=sorted(selected);idx={v:i for i,v in enumerate(selected)};vs=[];inside=[]
    for old in selected:
        incoming=[e for e in edges if e[0]==old]
        if old==root:inc={'state':'root','relation':'root'}
        else:
            c,h,r=incoming[0]
            inc={'state':'consumed','head_vertex':idx[h],'relation':r} if h in idx else port(c,h,r,h)
        omitted=[]
        for c,h,r in edges:
            if h==old:
                if c in idx:inside.append({'child':idx[c],'head':idx[h],'relation':r})
                else:omitted.append(port(c,h,r,c))
        vs.append({'vertex':idx[old],'shape':deepcopy(SHAPES[old]),'lexical':{'lemma_sha256':raw_hash(LEMMAS[old])},'protected':SHAPES[old]['upos'] not in ('NOUN','ADJ'),'incoming':inc,'outbound_open':sorted(omitted,key=canonical),'outbound_state':'open' if omitted else 'closed_complete_basic_star'})
    body={'kind':'root_singleton' if len(vs)==1 else 'edge' if len(vs)==2 else 'star2' if len(vs)==3 else 'star3','vertices':vs,'edges':sorted(inside,key=canonical),'order_pairs':[{'before':idx[i],'after':idx[j],'adjacent':j-i==1} for i,j in combinations(selected,2)],'abstraction':'literal','scope':'unresolved','semantic_claim':False,'complete_basic_stars_only':True}
    return {'body':body,'support':{'document_count':2 if reusable else 1,'witness_count':2 if reusable else 1,'slots':{},'reusable':reusable},'witness_sha256':[sha({'invented_fixture_witness':sha(body),'index':i}) for i in range(2 if reusable else 1)]}

def fragments(tree=BASE,reusable=True):return [fragment(tree,[c,h],reusable=reusable) for c,h,r in tree]
def case(cid,bank,expected,*,t=None,raw='Zevu firps drelum .',special=None):
    return {'id':cid,'raw':raw,'tokens':tokens() if t is None else t,'catalogue':bank,'expected':expected,'special':special}

def expected(edges,admitted=True,*,t=None,root=1):
    t=tokens() if t is None else t
    return {'span_indices':list(range(len(t))),'readings':[i['readings'][0]['id'] for i in t],'root':root,'edges':[list(e) for e in sorted(edges)],'admitted':admitted}

def build():
    result=[case('R4-01-overlap-complete',fragments(),[expected(BASE)]),
            case('R4-02-missing-punctuation-edge',fragments()[:-1],[]),
            case('R4-03-missing-object-edge',fragments()[:1]+fragments()[2:],[]),
            case('R4-04-two-complete-trees',fragments()+fragments(ALT),[expected(BASE),expected(ALT)]),
            case('R4-05-nonreusable-competitor',fragments()+fragments(ALT,False),[expected(BASE),expected(ALT,False)]),
            case('R4-06-only-nonreusable',fragments(BASE,False),[expected(BASE,False)])]
    bank=fragments();bank[0]['body']['vertices'][1]['outbound_open'][0]['relation']='obl';result.append(case('R4-07-port-label-conflict',bank,[]))
    bank=fragments();bank[0]['body']['vertices'][1]['outbound_open'].append(deepcopy(bank[0]['body']['vertices'][1]['outbound_open'][0]));result.append(case('R4-08-port-multiplicity-conflict',bank,[]))
    bank=fragments();bank[0]['body']['order_pairs'][0]['adjacent']=False;result.append(case('R4-09-order-adjacency-conflict',bank,[]))
    t=tokens();t[2]['readings'][0]['shape']['feats']['Number']='Plur';t[2]['readings'][0]['id']=sha({k:v for k,v in t[2]['readings'][0].items() if k!='id'});result.append(case('R4-10-feature-mismatch',fragments(),[],t=t))
    t=tokens();t[0]['readings'][0]['lemma']='zevux';t[0]['readings'][0]['id']=sha({k:v for k,v in t[0]['readings'][0].items() if k!='id'});result.append(case('R4-11-literal-mismatch',fragments(),[],t=t))
    t=tokens();t[2]['readings'][0]['admitted']=False;t[2]['readings'][0]['id']=sha({k:v for k,v in t[2]['readings'][0].items() if k!='id'});result.append(case('R4-12-nonadmitted-reading',fragments(),[expected(BASE,False,t=t)],t=t))
    # Cyclic disconnected component plus root singleton. The edge fragments
    # each come from artificial graph topology; no complete rooted tree exists.
    cyc=[(0,2,'dep'),(2,3,'dep'),(3,0,'dep')];result.append(case('R4-13-cycle-disconnected',[*fragments(cyc),fragment(cyc,[1])],[]))
    bank=fragments();
    for f in bank:
        for v in f['body']['vertices']:
            if v['incoming']['state']=='root':v['incoming']=port(1,2,'dep',2)
    result.append(case('R4-14-no-root-evidence',bank,[]))
    # No extra token hidden through a byte gap. Complete nonwhitespace path cannot exist.
    result.append(case('R4-15-uncovered-raw-span',fragments(),[],t=tokens()[:-1]))
    # Multiple proof families must not create spurious distinct complete trees.
    result.append(case('R4-18-multiple-proofs-one-tree',fragments()+[fragment(BASE,[1]),fragment(BASE,[0,1,2])],[expected(BASE)]))
    # Actual typed abstraction only for an unprotected noun; exact support controls.
    bank=fragments();obj=bank[1];noun=next(v for v in obj['body']['vertices'] if v['shape']['upos']=='NOUN');slot=noun['vertex'];noun['lexical']={'slot':slot};obj['body']['abstraction']='abstract';obj['support']['slots']={str(slot):{'doc_count':2,'lemma_count':2,'cross_doc_distinct':True}}
    t=tokens();t[2]['surface']='velnum';t[2]['readings'][0]['lemma']='velnum';t[2]['readings'][0]['id']=sha({k:v for k,v in t[2]['readings'][0].items() if k!='id'})
    result.append(case('R4-19-unseen-exact-typed-slot',deepcopy(bank),[expected(BASE,t=t)],t=deepcopy(t),raw='Zevu firps velnum .'))
    t2=deepcopy(t);alt=deepcopy(t2[2]['readings'][0]);alt['lemma']='velnux';alt['id']=sha({k:v for k,v in alt.items() if k!='id'});t2[2]['readings'].append(alt)
    expected2=expected(BASE,t=t2);expected2['readings'][2]=alt['id'];result.append(case('R4-20-slot-lexical-choice-ambiguity',bank,[expected(BASE,t=t2),expected2],t=t2,raw='Zevu firps velnum .'))
    # Exact UTF-8 bytes, not character offsets.
    t=tokens();t[0]['surface']='Zévu';t[0]['end_byte']+=1
    for x in t[1:]:x['start_byte']+=1;x['end_byte']+=1
    result.append(case('R4-21-utf8-byte-span',fragments(),[expected(BASE,t=t)],t=t,raw='Zévu firps drelum .'))
    # Resource and tamper cases tested by actual adapter, no invented oracle semantics.
    result.append(case('R4-16-resource-cap',fragments(),[expected(BASE)],special='candidate_budget_below_required_exhaustion'))
    result.append(case('R4-17-catalogue-tamper',fragments(),[expected(BASE)],special='mutate_body_after_digest'))
    result.append(case('R4-22-uniqueness-exhaustion',fragments()+fragments(ALT),[expected(BASE),expected(ALT)],special='candidate_cap_one_for_two_distinct_complete_trees'))
    for c in result:
        for f in c['catalogue']:
            f['witness_sha256']=[sha({'invented_fixture_witness':sha(f['body']),'index':i}) for i in range(f['support']['witness_count'])]
    return result

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=pathlib.Path,required=True);a=p.parse_args()
    rows=build()
    for c in rows:
        if c['special']:continue
        actual=predict(c);assert sorted(actual['trees'],key=canonical)==sorted(c['expected'],key=canonical),(c['id'],actual)
    with a.output.open('xb') as f:f.write(canonical({'schema':'authored-r4-composition-fixture-v1','cases':rows})+b'\n')
    print(json.dumps({'fixtures':len(rows),'expected_oracle_checked':len(rows)-3,'sha256':raw_hash(a.output.read_text())}))
if __name__=='__main__':main()
