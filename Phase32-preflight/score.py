import json,pathlib
D=pathlib.Path(__file__).parent
r=json.load(open(D/'test-report.json'));meta=json.load(open(D/'test-meta.json'))
def rate(a,b):return a/b if b else 0
def stats(v):
 p=rate(v['atom_tp'],v['atom_pred']);q=rate(v['atom_tp'],v['atom_gold']);return {**v,'exact_all':rate(v['correct'],v['n']),'answered_accuracy':rate(v['correct'],v['answered']),'coverage':rate(v['answered'],v['n']),'atom_f1':2*p*q/(p+q)if p+q else 0}
s={k:stats(v)for k,v in r['metrics'].items()};cats={k:{a:stats(b)for a,b in v.items()}for k,v in r['categories'].items()}
structural=[k for k in cats if 'recursion'in k.lower()or'pp_to_subj'in k.lower()or'obj_pp_to_subject'in k.lower()]
def agg(tags,k):
 a={}; 
 for t in tags:
  for f in ['n','answered','correct','used_recursion','atom_tp','atom_gold','atom_pred']:a[f]=a.get(f,0)+cats[t][k][f]
 return stats(a) if a else stats(dict(n=0,answered=0,correct=0,used_recursion=0,atom_tp=0,atom_gold=0,atom_pred=0))
st={k:agg(structural,k)for k in s}
p=s['recursive'];g={
'1_novel_source':meta['counts']['eligible']>=10000 and len(cats)>=15,
'2_all_exact':p['exact_all']>=.70,
'3_answered_and_coverage':p['answered_accuracy']>=.90 and p['coverage']>=.70,
'4_typed_recursive_gain':p['exact_all']-s['untyped']['exact_all']>=.05,
'5_structural_composition':st['recursive']['exact_all']>=.50 and st['recursive']['exact_all']-st['typed']['exact_all']>=.20,
}
out={'primary':'recursive','metrics':s,'structural_tags':structural,'structural':st,'categories':cats,'gates':g,'passed':sum(g.values()),'unsupported_gold':r['unsupported_gold'],'meta':meta}
(D/'score.json').write_text(json.dumps(out,indent=2));print(json.dumps({'metrics':s,'structural':st,'gates':g,'structural_tags':structural,'unsupported_gold':r['unsupported_gold']},indent=2))
