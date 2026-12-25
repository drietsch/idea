#!/usr/bin/env python3
"""Synthetic mechanics only; deliberately no corpus/archived member access."""
import pathlib, sys
import scan as m
q=m.q
HERE=pathlib.Path(__file__).resolve().parent
def sentence(doc,sid,noun,adj='violet',wrapper=False):
    items=[
      ('How','how','ADV','WRB','PronType=Int',2,'advmod'),
      ('many','many','ADJ','JJ','Degree=Pos',4,'amod'),
      (adj,adj,'ADJ','JJ','Degree=Pos',4,'amod'),
      (noun,noun[:-1],'NOUN','NNS','Number=Plur',5,'obj'),
      ('glide','glide','VERB','VBP','VerbForm=Fin',0,'root'),
      ('?','?','PUNCT','.','_',5,'punct')]
    text=' '.join(x[0] for x in items[:-1])+'?'
    rows=[f'# newdoc id = {doc}',f'# sent_id = {sid}',f'# text = {text}']
    for i,(f,l,u,x,fs,h,r) in enumerate(items,1):
        if wrapper and i==1:rows.append('1-2\tHowmany\t_\t_\t_\t_\t_\t_\t_\t_')
        rows.append('\t'.join(map(str,[i,f,l,u,x,fs,h,r,'_','_'])))
    return ('\n'.join(rows)+'\n\n').encode()
def check():
    data=sentence('invented-d1','qb1','méruns')+sentence('invented-d2','qb2','záfirs')+sentence('invented-d3','qb3','méruns',wrapper=True)
    s=list(q.parse_train(data));sp=q.read_exact_spans(s[0])
    assert sp[3][1]-sp[3][0]==len('méruns'.encode())
    assert m.eligibility(s[2])=='wrapper_or_empty'
    assert all(len(ids)<len(s[0].tokens) for ids,_ in m.projections(s[0]))
    body,w=m.make(s[0],(2,4),'edge','abstract',sp)
    assert m.verify_witness(s[0],body,w,sp)
    import copy
    fake=copy.deepcopy(body);fake['vertices'][1]['outbound_open']=[];fake['vertices'][1]['outbound_state']='closed_complete_basic_star'
    forged={**w,'fragment_sha256':q.digest(fake)}
    try:m.verify_witness(s[0],fake,forged,sp);raise AssertionError('false star closure accepted')
    except ValueError:pass
    wrong=copy.deepcopy(w);wrong['complete_star_receipts'][1]['all_basic_children'].pop()
    try:m.verify_witness(s[0],body,wrong,sp);raise AssertionError('omitted original child accepted')
    except ValueError:pass
    assert body['vertices'][1]['outbound_state']=='open'
    assert body['vertices'][1]['incoming']['state']=='open'
    assert body['vertices'][0]['incoming']['state']=='consumed'
    assert len(body['vertices'][1]['outbound_open'])==1
    assert len(body['vertices'][0]['outbound_open'])==1
    root,r=m.make(s[0],(5,),'root_singleton','literal',sp)
    assert root['vertices'][0]['incoming']['state']=='root'
    assert root['vertices'][0]['outbound_state']=='open'
    star,_=m.make(s[0],(2,3,4),'star2','abstract',sp)
    assert star['vertices'][2]['outbound_state']=='closed_complete_basic_star'
    assert star['vertices'][0]['outbound_state']=='open'
    b2,w2=m.make(s[1],(2,4),'edge','abstract',q.read_exact_spans(s[1]))
    assert body==b2
    assert m.replay_support([w,w2],body)['reusable']
    assert not m.replay_support([w,w],body)['reusable']
    same_doc={**w2,'document_sha256':w['document_sha256']}
    assert not m.replay_support([w,same_doc],body)['reusable']
    same_lemma={**w2,'slot_lemma_sha256':w['slot_lemma_sha256']}
    assert not m.replay_support([w,same_lemma],body)['reusable']
    assert m.support_fast([w,w2],body)==m.replay_support([w,w2],body)
    malformed={**w2,'slot_lemma_sha256':{}}
    try:m.replay_support([w,malformed],body);raise AssertionError('tamper accepted')
    except ValueError:pass
    from dataclasses import replace
    assert m.eligibility(replace(s[0],text='unknown text'))=='nonexact_utf8_spans'
    tiny=replace(s[0],tokens=(replace(s[0].tokens[4],id=1),),text='glide')
    assert m.projections(tiny)==[]
    try:m.make(s[0],tuple(range(1,7)),'star3','literal',sp);raise AssertionError('full tree accepted')
    except ValueError:pass
    denom,catalog,counts=m.collect(data)
    assert denom['sentences']==3 and denom['selected_eligible']==2 and denom['selected_wrapper_or_empty']==1
    assert any(v['support']['reusable'] for v in catalog.values())
    assert all(len(v['body']['vertices'])<6 for v in catalog.values())
    return {'status':'passed','source':'authored synthetic only','sentences':3,'checks':'unicode,wrapper,root,star,ports,duplicates,slot diversity,tamper,span,strict subset,aggregate',
            'authored_catalog_count':len(catalog),'authored_witness_count':sum(len(v['witnesses']) for v in catalog.values()),
            'scanner_sha256':m.file_sha(HERE/'scan.py'),'preregistration_sha256':m.file_sha(HERE/'PREREGISTRATION.md'),
            'authored_tests_sha256':m.file_sha(HERE/'test_authored.py')}
if __name__=='__main__':
    receipt=check();q.write_json(HERE/'AUTHORED-MECHANICS.json',receipt);print(q.canon(receipt).decode())
