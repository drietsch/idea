"""Authored syntax/score smoke only, no source bundle or network."""
import collections,contextlib,io,json,tempfile,pathlib
import masc_role_gate as m
T='Néva helped Oril.'
PTB='((S (NP-SBJ (NNP Néva)) (VP (VBD helped) (NP (NNP Oril))) (. .)))'
EXP='oanc/masc/written/00/unit'
PROP=EXP+' 0 1 gold help-v help.01 ----- 0:1-ARG0 1:0-rel 2:1-ARG1'
SK='\n'.join(' '.join([EXP,'0',str(i),'[WORD]',tag,'-',lemma,rs,role])for i,(tag,lemma,rs,role)in enumerate([('NNP','-','-','(ARG0*)'),('VBD','help','help.01','(V*)'),('NNP','-','-','(ARG1*)'),('.','-','-','*')]))
frames={'help.01':{'predicate_lemma':'help','aliases':[],'roles':[{'id':'ARG0'},{'id':'ARG1'}]}}
s=m.align_document(T,m.parse_trees(PTB))[0];assert s['spans']==[(0,5),(6,12),(13,17),(17,18)]
st=collections.Counter();sk,_,ok=m.parse_skel(SK,EXP,st);assert ok;pp,_,ok=m.parse_prop(PROP,EXP,st);assert ok
r=m.gold_for_sentence(s,sk[0],pp[0],frames,st);assert len(r['events'])==1 and r['simple_local_nominal_phrase'];assert r['events'][0]['args'][0]['phrase']==[0,5]
# Nonexact source, nonunique, trace-bearing/compound and mismatched pointer.
for raw in ['Néva helped Oril. extra','Néva helped Other.']:
 try:m.align_document(raw,m.parse_trees(PTB));raise AssertionError('admitted mismatch')
 except ValueError:pass
assert m.gold_for_sentence(s,sk[0],[{**pp[0][0],'args':['0:0-ARG0','1:0-rel','1:0-ARG1']}],frames,collections.Counter())['events']==[]
z=m.align_document('Néva arrived.',m.parse_trees('((S (NP-SBJ (NNP Néva) (-NONE- *T*)) (VP (VBD arrived)) (. .)))'))[0]
for ptr in ['0:1','0:0*2:0']:
 try:m.pointer(z,ptr);raise AssertionError('admitted trace/compound')
 except ValueError:pass
with tempfile.TemporaryDirectory()as d:
 q=pathlib.Path(d);m.rows_write(q/'inputs',[{'id':'authored','text':T}]);m.rows_write(q/'gold',[{'id':'authored','document':'authored-unit',**r}])
 event=r['events'][0].copy();event['args']=[{**a,'head':a['phrase'],'identity_resolved':False}for a in event['args']];event['world_commitment']=False
 pred={'id':'authored','status':'candidate','candidates':[event],'world_commitment':False,'selected_roleset':None,'selected_role_mapping':None};m.rows_write(q/'pred',[pred]);from types import SimpleNamespace
 b=io.StringIO()
 with contextlib.redirect_stdout(b):m.score(SimpleNamespace(inputs=q/'inputs',gold=q/'gold',pred=q/'pred'))
 read=json.loads(b.getvalue());assert read['subgroups']['all']['unique_exact']==1 and read['subgroups']['all']['gold_events_matched']==1 and read['sample_floor'] is False
print('PASS exact UTF-8 source alignment, independent phrase pointers, skeleton equality, trace/compound rejection, mismatched source rejection and one authored scorer smoke (sample floor deliberately false)')
