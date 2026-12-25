#!/usr/bin/env python3
"""Authored syntax teacher only; not human semantics or independent English evaluation."""
import argparse,hashlib,json,pathlib,subprocess,re
P=pathlib.Path; canon=lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode();raw=lambda x:hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest();jd=lambda x:raw(canon(x));sha=lambda p:raw(p.read_bytes())
class R:
 def __init__(self,b,db,o):self.bin=str(b.resolve());self.db=str(db.resolve());self.out=o;self.i=0;o.mkdir(exist_ok=False,parents=True)
 def call(self,op,expected=True,**kw):
  self.i+=1;p=self.out/f'{self.i:03}-{op}.json';req={'op':op,**kw};p.with_suffix('.request.json').write_bytes(canon(req));r=subprocess.run([self.bin,self.db,'serve'],input=canon(req)+b'\n',capture_output=True,timeout=120);assert r.returncode==0 and len(r.stdout.splitlines())==1;d=json.loads(r.stdout);p.write_bytes(canon(d));assert d['ok']==expected,(op,d.get('error'));return d.get('result')
 def audit(self):return json.loads(subprocess.check_output([self.bin,self.db,'snapshot-audit'],timeout=60))
 def files(self):
  d=P(self.db).parent;return {str(p.relative_to(d)):sha(p) for p in d.rglob('*') if p.is_file()and not p.name.endswith('.idea.lock')}
def authored(color,plural,lemma,i):
 sentence=f'How many {color} {plural} are there?'; specs=[('How','how','ADV','WRB',{'PronType':'Int'},'operator'),('many','many','ADJ','JJ',{'Degree':'Pos'},'operator'),(color,color,'ADJ','JJ',{'Degree':'Pos'},'attribute_modifier'),(plural,lemma,'NOUN','NNS',{'Number':'Plur'},'restrictor_head'),('are','be','VERB','VBP',{'Mood':'Ind','Number':'Plur','Person':'3','Tense':'Pres','VerbForm':'Fin'},'predicate'),('there','there','PRON','EX',{'PronType':'Dem'},'expletive'),('?','?','PUNCT','.',{},'punctuation')];tokens=[];offset=0
 for surface,l,upos,xpos,feats,role in specs:
  at=sentence.index(surface,offset);end=at+len(surface);tokens.append({'start_byte':len(sentence[:at].encode()),'end_byte':len(sentence[:end].encode()),'surface':surface,'lemma':l,'upos':upos,'xpos':xpos,'feats':feats,'role':role});offset=end
 edges=[{'child':c,'head':h,'relation':d}for c,h,d in [(0,1,'advmod'),(1,3,'amod'),(2,3,'amod'),(3,4,'nsubj'),(4,None,'root'),(5,4,'expl'),(6,4,'punct')]]
 ann=dict(schema='a9q-declared-authored-syntax-teacher-v1',sentence=sentence,tokens=tokens,edges=edges,scope='whole_scene',visibility='none',negation='none',reference='none');src={'source_id':'a9q-authored-grammar-teacher','source_kind':'authored_syntax_teaching','artifact_sha256':raw('a9q-authored-grammar-artifact-v1'),'license_sha256':raw('a9q-authored-grammar-license-v1'),'row_sha256':raw(sentence),'group_sha256':raw(f'a9q-authored-teacher-group-{i}'),'annotation_sha256':jd(ann),'source_receipt_sha256':jd({'classification':'explicit authored typed parse and scope teaching only','annotation_sha256':jd(ann),'source_group':i}),'typed_parse_attested':True}
 return {'observation_id':f'a9q-authored-grammar-observation-{i}','sentence':sentence,'tokens':tokens,'edges':edges,'scope':'whole_scene','visibility':'none','negation':'none','reference':'none','source':src,'persist_observation':True}
def run(b,db,o):
 r=R(b,db,o);before=r.audit();id='a9q-authored-grammar-lab-v1';start=r.call('question-grammar-start',id=id,spec={'mode':'authored_teaching','persist_inquiry':True});obs1=authored('blue','circles','circle',0);obs2=authored('yellow','triangles','triangle',1);recs=[]
 for obs in (obs1,obs2):
  result=r.call('question-grammar-observe',id=id,observation=obs);recs.append(result)
  r.call('question-grammar-replay',id=id,request={'kind':'observation','observation':obs},receipt=result)
 q='How many blue triangles are there?';states=[]
 for text in [q,'How many blue triangles are there in each box?','How many blue triangles can you see?','How many red triangles are there?','How many blue cubes are there?']:
  pre=r.files();p=r.call('question-grammar-propose',id=id,sentence=text);v=r.call('question-grammar-replay',id=id,request={'kind':'proposal','sentence':text},receipt=p);assert r.files()==pre;states.append({'authored_question':text,'status':p.get('status'),'candidate_count':len(p.get('candidates',[])),'replay_status':v.get('status'),'human_semantics_acquired':p.get('human_semantics_acquired',False)})
 assert states[0]['status']=='syntax_candidate_requires_attestation' and states[0]['candidate_count']==1,states[0];assert all(x['status']!='syntax_candidate_requires_attestation' for x in states[1:]);cold=r.call('question-grammar-status',id=id);after=r.audit();assert before['records']<after['records'];assert not any(x['human_semantics_acquired'] for x in states)
 report={'schema':'a9q-authored-question-grammar-smoke-v1','classification':'explicit authored syntax teacher only; not actual human grammar acquisition or English meaning','teaching_observations':2,'results':states,'records_before':before['records'],'records_after':after['records'],'logical_after':after['logical_sha256'],'human_semantics_acquired':False,'developer_fixture':True};(o/'SUMMARY.json').write_bytes(canon(report));print(json.dumps(report))
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('binary',type=P);p.add_argument('db',type=P);p.add_argument('out',type=P);a=p.parse_args();run(a.binary,a.db,a.out)
