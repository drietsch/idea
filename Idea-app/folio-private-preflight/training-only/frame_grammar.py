#!/usr/bin/env python3
"""Authored source-only proof of concept: explicit typed monotonic frame inventory.
No corpus input or execution entry point. Learn only from supplied fixture pairs.
No learned weights, gold truth labels, world facts, synonym or sense inference.
"""
from dataclasses import dataclass
import re,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from monadic_oracle import parse, symbols, Refuse

MAX_TOKENS=32
MAX_ALIGNMENTS=256
MAX_RULES=256
MAX_MATCH_STATES=4096
MAX_SYMBOLS=8
MAX_RECEIPTS=8192
MAX_ALTERNATIVE_AST=64

def tokenize(raw):
    if not isinstance(raw,str)or len(raw.encode())>1024:raise Refuse("raw_byte_budget")
    # Do not silently drop nonspace punctuation or unsupported text.
    out=tuple(m.group().casefold()for m in re.finditer(r"\w+|[^\w\s]",raw,re.UNICODE))
    if not out or len(out)>MAX_TOKENS:raise Refuse("raw_token_budget")
    return out

def spelling(name):
    # Explicit orthographic convention only, not an English synonym or
    # lexical meaning assertion. CamelCase and underscores split names.
    parts=re.sub(r"([a-z0-9])([A-Z])",r"\1 \2",name).replace("_"," ")
    return tuple(parts.casefold().split())

def abstract(f,slots,env=()):
    op=f[0]
    if op=="atom":
        kind,name=f[2]
        term=("bound",len(env)-1-env.index(name))if kind=="var"else slots[("constant",name)]
        return ("atom",slots[("predicate",f[1])],term)
    if op=="¬":return (op,abstract(f[1],slots,env))
    if op in ("∀","∃"):return (op,abstract(f[2],slots,env+(f[1],)))
    return (op,*(abstract(x,slots,env)for x in f[1:]))

def instantiate(f,values):
    if f[0]=="atom":
        p=values[f[1]];t=f[2]
        return ("atom",p,t if t[0]=="bound"else ("constant",values[t]))
    return (f[0],*(instantiate(x,values)for x in f[1:]))

def align(raw,formula):
    ts=tokenize(raw);f=parse(formula);preds,constants=set(),set();symbols(f,preds,constants)
    typed=[("predicate",x)for x in sorted(preds)]+[("constant",x)for x in sorted(constants)]
    if not typed or len(typed)>MAX_SYMBOLS or preds&constants:raise Refuse("typed_symbol_limit")
    # Every explicit orthographic occurrence of a semantic name must be
    # accounted for; overlapping names create a refusal, not first match.
    span_map=[]
    for typ,name in typed:
        w=spelling(name)
        hits=tuple((i,i+len(w))for i in range(len(ts)-len(w)+1)if ts[i:i+len(w)]==w)
        if not hits:raise Refuse("unaligned_gold_symbol")
        span_map.append((typ,name,hits))
    flat=sorted((a,b,typ,name)for typ,name,hits in span_map for a,b in hits)
    if len(flat)>MAX_ALIGNMENTS:raise Refuse("alignment_budget")
    if any(b>c for (a,b,_,_),(c,d,_,_)in zip(flat,flat[1:])):raise Refuse("overlapping_literal_alignment")
    # Allocate typed slots in first-mention order. Multiple exact lexical
    # occurrences of same symbol retain identity constraints.
    slots={};bindings={};out=[];cursor=0
    for a,b,typ,name in flat:
        k=(typ,name)
        if k not in slots:
            slot=(typ,sum(1 for x in slots.values()if x[0]==typ));slots[k]=slot
            bindings[slot]=ts[a:b]
        slot=slots[k];out.extend(("literal",x)for x in ts[cursor:a]);out.append(("slot",slot))
        cursor=b
    out.extend(("literal",x)for x in ts[cursor:])
    return tuple(out),abstract(f,slots),bindings

@dataclass(frozen=True)
class Example:
    group:str
    receipt_id:str
    raw:str
    formula:str

class Grammar:
    def __init__(self):
        self.rules={}
        self.lexicon={}
        self.rejections=[]
        self.complete=False
        self.started=False
    def learn(self,examples):
        if self.started:raise Refuse("single_frozen_training_run_required")
        self.started=True
        seen_ids=set()
        for e in examples:
            if e.receipt_id in seen_ids:raise Refuse("duplicate_training_receipt")
            seen_ids.add(e.receipt_id)
            if len(seen_ids)>MAX_RECEIPTS:raise Refuse("training_receipt_budget")
            try:frame,ast,bindings=align(e.raw,e.formula)
            except Refuse as err:
                self.rejections.append((e.receipt_id,str(err)));continue
            if len(self.rules)>=MAX_RULES and frame not in self.rules:raise Refuse("rule_inventory_budget")
            choices=self.rules.setdefault(frame,{})
            if len(choices)>=MAX_ALTERNATIVE_AST and ast not in choices:raise Refuse("alternative_ast_budget")
            row=choices.setdefault(ast,[])
            row.append((e.receipt_id,e.group,bindings))
            for (typ,_),words in bindings.items():
                self.lexicon.setdefault((typ,words),set()).add((e.receipt_id,e.group))
        self.complete=True
    def inventory(self):
        rows=[]
        for frame,alternatives in self.rules.items():
            status="conflict"if len(alternatives)>1 else "insufficient_support"
            if len(alternatives)==1:
                ast,ev=next(iter(alternatives.items()))
                slots=set().union(*(set(b)for _,_,b in ev))
                # More than repetition: each slot has at least two distinct
                # lexical instantiations witnessed across distinct groups.
                groups={g for _,g,_ in ev}
                support=all(any(g1!=g2 and b1[s]!=b2[s] for _,g1,b1 in ev for _,g2,b2 in ev)for s in slots)
                if len(groups)>=2 and support:status="eligible"
            rows.append((frame,status,alternatives))
        return rows
    def _matches(self,frame,tokens):
        steps=0;out=[]
        def rec(i,j,values):
            nonlocal steps
            steps+=1
            if steps>MAX_MATCH_STATES:raise Refuse("frame_match_budget")
            if i==len(frame):
                if j==len(tokens):out.append(values)
                return
            kind,word=frame[i]
            if kind=="literal":
                if j<len(tokens)and tokens[j]==word:rec(i+1,j+1,values)
                return
            typ=word[0]
            options=[values[word]]if word in values else sorted(w for (t,w),ev in self.lexicon.items()if t==typ and ev)
            for w in options:
                if tokens[j:j+len(w)]!=w:continue
                if word not in values and any(other[0]==typ and v==w for other,v in values.items()):continue
                rec(i+1,j+len(w),{**values,word:w})
        rec(0,0,{})
        return out
    def predict(self,raw):
        if not self.complete:return {"status":"unsealed_training_inventory","formula":None}
        tokens=tokenize(raw);admitted=[];blocking=[]
        try:
            for frame,status,alternatives in self.inventory():
                for binding in self._matches(frame,tokens):
                    if status!="eligible":blocking.append((frame,status,binding));continue
                    ast=next(iter(alternatives));admitted.append(instantiate(ast,binding))
        except Refuse as e:return {"status":"resource_limit","reason":str(e),"formula":None}
        if blocking:return {"status":"unresolved_relevant_rule","formula":None,"blockers":len(blocking),"admitted":len(admitted)}
        if not admitted:return {"status":"unsupported","formula":None}
        if len(set(admitted))!=1:return {"status":"ambiguous","formula":None,"alternatives":len(set(admitted))}
        return {"status":"conditional_literal_formula","formula":admitted[0],"admitted":len(admitted),"world_commitment":False}

if __name__=="__main__":
    import unittest
    def E(g,i,raw,f):return Example(g,i,raw,f)
    examples=[
       E("g1","a","Every prism is solid.","∀x (Prism(x) → Solid(x))"),
       E("g2","b","Every lantern is bright.","∀y (Lantern(y) → Bright(y))"),
       E("g3","c","Some pebble is rounded.","∃x (Pebble(x) ∧ Rounded(x))"),
       E("g4","d","Some tile is ceramic.","∃y (Tile(y) ∧ Ceramic(y))"),
    ]
    class Test(unittest.TestCase):
        def test_generalization(self):
            g=Grammar();g.learn(examples);self.assertEqual([x[1]for x in g.inventory()],["eligible","eligible"])
            r=g.predict("Every lantern is solid.");self.assertEqual(r["status"],"conditional_literal_formula")
            self.assertEqual(r["formula"],("∀",("→",("atom",("lantern",),("bound",0)),("atom",("solid",),("bound",0)))))
            self.assertEqual(g.predict("Some prism is ceramic.")["status"],"conditional_literal_formula")
            self.assertEqual(g.predict("Every unknown is bright.")["status"],"unsupported")
            self.assertEqual(g.predict("The prism is solid.")["status"],"unsupported")
        def test_conflict(self):
            g=Grammar();g.learn(examples+[E("g5","e","Every copper is metal.","∃x (Copper(x) ∧ Metal(x))")])
            self.assertEqual(g.predict("Every lantern is solid.")["status"],"unresolved_relevant_rule")
        def test_same_group_no_promotion(self):
            g=Grammar();g.learn([examples[0],E("g1","b","Every lantern is bright.","∀y (Lantern(y) → Bright(y))")])
            self.assertEqual(g.predict("Every lantern is solid.")["status"],"unresolved_relevant_rule")
        def test_unaligned_and_overlap(self):
            with self.assertRaises(Refuse):align("A polished stone glows.","Glow(rock)")
            with self.assertRaises(Refuse):align("Blue glass gleams.", "∃x (BlueGlass(x) ∧ Glass(x))")
        def test_atomic_failure(self):
            g=Grammar()
            with self.assertRaises(Refuse):g.learn([examples[0],examples[1],examples[0]])
            self.assertEqual(g.predict("Every lantern is solid.")["status"],"unsealed_training_inventory")
        def test_identity(self):
            frame,ast,bind=align("Every prism is prism.","∀x (Prism(x) → Prism(x))")
            self.assertEqual(len(bind),1);self.assertEqual(sum(k=="slot"for k,v in frame),2)
    unittest.main()
