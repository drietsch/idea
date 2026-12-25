#!/usr/bin/env python3
"""Explicitly exposed development fixtures, not a held-out generator."""
from window_gate import *

def annot(p,sentence,agent,theme,occ=0,role='agent'):
    raw=p.encode();s=sentence.encode();a=-1
    for _ in range(occ+1):a=raw.index(s,a+1)
    def span(t):
        x=t.encode();i=s.index(x)+a;return {'start_byte':i,'end_byte':i+len(x),'text':t}
    roles={'agent':span(agent),'theme':span(theme)}
    return {'answer':roles[role],'whole':span(sentence),'predicate_span':span('helped'),'predicate':'help','answer_role':role,'roles':roles}
def fixture(id,stratum,parts,question,witnesses):
    p='\n\n'.join(parts)
    return {'id':'a9k-authored-dev-'+id,'stratum':stratum,'lineage':'a9k-dev-'+id,'passage':p,'question':question,'gold':[annot(p,*w) for w in witnesses]}
def population():
    barrier='z'*16385+'.'
    q='Who helped a dog?'
    return {'schema':SCHEMA,'designation':'authored-dev-only','cases':[
        fixture('early','ordinary',['Ári helped a dog.','Seli helped a cat.'],q,[('Ári helped a dog.','Ári','a dog')]),
        fixture('late','late',['Runi helped a cat.',barrier,'Mavó helped a dog.'],q,[('Mavó helped a dog.','Mavó','a dog')]),
        fixture('wrong-role','decoy',['A dog helped Miro.',barrier,'Tavi helped a dog.'],q,[('Tavi helped a dog.','Tavi','a dog')]),
        fixture('negated','decoy',['Yeli did not help a dog.',barrier,'Kóvi helped a dog.'],q,[('Kóvi helped a dog.','Kóvi','a dog')]),
        fixture('none','no_witness',['A dog helped Nivo.','Fari helped a cat.'],q,[]),
        fixture('conditional','no_witness',['Líro helped Zeni.'],'Who helped Zeni?',[]),
        fixture('duplicate-offset','identity_resource',['Évi helped a dog.',barrier,'Évi helped a dog.'],q,[('Évi helped a dog.','Évi','a dog',0),('Évi helped a dog.','Évi','a dog',1)]),
        fixture('period-barrier','identity_resource',['Nóri helped a dog.','X. '*33,'Pála helped a dog.'],q,[('Nóri helped a dog.','Nóri','a dog'),('Pála helped a dog.','Pála','a dog')]),
        fixture('late-four','late',['Runi helped a cat.',barrier,'Tavi helped a cat.',barrier,'Pela helped a cat.',barrier,'Oli helped a cat.',barrier,'Véna helped a dog.'],q,[('Véna helped a dog.','Véna','a dog')]),
        fixture('cross-only','identity_resource',['Hula helped',barrier,'a dog.'],q,[]),
    ]}

def exposure(pop):
    texts=set();ids=set()
    norm=lambda x:''.join(c for c in x.casefold() if c.isalnum())
    for c in pop['cases']:
        for v in (c['passage'],c['question'],c['passage']+'\0'+c['question'],c['lineage'],canon(c['gold']).decode(),*c['passage'].split('\n\n')):texts.add(textsha(norm(v)))
        for v in (c['id'],c['lineage']):ids.add(textsha(v))
        for w in plan(c['passage'])[0]:
            texts.add(textsha(norm(c['passage'].encode()[slice(*w['original_range'])].decode())));ids.add(textsha(w['window_id']))
    return {'schema':'a9k-authored-dev-exposure-v1','source_sha256':filehash(__file__),'text_sha256':sorted(texts),'id_sha256':sorted(ids),'scope':'all authored DEV cases including direct smoke, never independent data'}
if __name__=='__main__':
    p=population();validate_cases(p,True);root=P(__file__).parent
    atomic(root/'AUTHORED-DEV.json',p);atomic(root/'DEV-EXPOSURE.json',exposure(p))
