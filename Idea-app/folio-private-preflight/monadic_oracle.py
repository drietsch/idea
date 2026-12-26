#!/usr/bin/env python3
"""Independent equality-free monadic FOL gold oracle. No IDEA or data import."""
import itertools
import re
from dataclasses import dataclass

class Refuse(ValueError):
    pass

# Complete recognition of this declared Unicode syntax only, no guessed
# operators, relation dropping, hidden normalization or implicit quantifier.
TOK = re.compile(r"\s+|[A-Za-z_][A-Za-z0-9_]*|[∀∃¬∧∨→↔⊕(),]")
RESERVED_VARIABLE = frozenset("xyzuvw")
MAX_TOKENS = 512
MAX_DEPTH = 32
MAX_PREDS = 4
MAX_CONSTS = 3
MAX_MODELS = 250_000
MAX_STEPS = 4_000_000

def tokenize(text):
    if not isinstance(text, str) or not text or len(text.encode("utf-8")) > 8192:
        raise Refuse("formula_bytes_or_type")
    tokens = []
    pos = 0
    while pos < len(text):
        m = TOK.match(text, pos)
        if m is None:
            raise Refuse("outside_declared_formula_alphabet")
        pos = m.end()
        if not m.group().isspace():
            tokens.append(m.group())
        if len(tokens) > MAX_TOKENS:
            raise Refuse("formula_token_budget")
    return tokens

def ident(s):
    return s is not None and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", s) is not None and len(s) <= 64

class Parser:
    def __init__(self, formula):
        self.tokens = tokenize(formula)
        self.at = 0
    def peek(self):
        return self.tokens[self.at] if self.at < len(self.tokens) else None
    def take(self, expected=None):
        s = self.peek()
        if s is None or expected is not None and s != expected:
            raise Refuse("unexpected_formula_token")
        self.at += 1
        return s
    def guarded(self, depth):
        if depth > MAX_DEPTH:
            raise Refuse("formula_depth_budget")
    def expr(self, env, d):
        self.guarded(d)
        left = self.implies(env,d+1)
        if self.peek() in ("↔","⊕"):
            op = self.take()
            left = (op,left,self.implies(env,d+1))
        if self.peek() in ("↔","⊕"):
            raise Refuse("ambiguous_equivalence_xor_chain")
        return left
    def implies(self, env, d):
        self.guarded(d)
        left = self.disj(env,d+1)
        return ("→",left,self.implies(env,d+1)) if self.peek()=="→" and self.take()=="→" else left
    def disj(self,env,d):
        self.guarded(d)
        left=self.conj(env,d+1)
        while self.peek()=="∨":
            self.take();left=("∨",left,self.conj(env,d+1))
        return left
    def conj(self,env,d):
        self.guarded(d)
        left=self.unary(env,d+1)
        while self.peek()=="∧":
            self.take();left=("∧",left,self.unary(env,d+1))
        return left
    def unary(self,env,d):
        self.guarded(d)
        t=self.take()
        if t=="(":
            left=self.expr(env,d+1);self.take(")");return left
        if t=="¬":
            return (t,self.unary(env,d+1))
        if t in ("∀","∃"):
            v=self.take()
            if not ident(v) or v in env:
                raise Refuse("invalid_or_shadowed_binder")
            return (t,v,self.unary(env+(v,),d+1))
        if not ident(t):
            raise Refuse("invalid_predicate")
        self.take("(")
        term=self.take()
        if not ident(term):
            raise Refuse("function_or_invalid_term")
        if self.peek()!=")":
            raise Refuse("nonunary_predicate_or_function")
        self.take(")")
        if term in env:
            return ("atom",t,("var",term))
        if term in RESERVED_VARIABLE:
            raise Refuse("free_or_unbound_variable")
        return ("atom",t,("const",term))
    def parse(self):
        f=self.expr((),0)
        if self.peek() is not None:
            raise Refuse("unparsed_formula_suffix")
        return f

def parse(text):
    return Parser(text).parse()

def symbols(f, preds, consts, d=0):
    if d>MAX_DEPTH:
        raise Refuse("formula_ast_depth_budget")
    op=f[0]
    if op=="atom":
        preds.add(f[1])
        if f[2][0]=="const":
            consts.add(f[2][1])
    elif op=="¬":
        symbols(f[1],preds,consts,d+1)
    elif op in ("∀","∃"):
        symbols(f[2],preds,consts,d+1)
    else:
        for x in f[1:]:
            symbols(x,preds,consts,d+1)

@dataclass
class Budget:
    steps: int=0
    models: int=0
    def step(self):
        self.steps+=1
        if self.steps>MAX_STEPS:
            raise Refuse("independent_evaluation_step_budget")

def evaluate(f, types, constants, predicates, bound, budget):
    budget.step()
    op=f[0]
    if op=="atom":
        kind,name=f[2]
        t=(bound if kind=="var" else constants)[name]
        return bool(t & predicates[f[1]])
    if op=="¬":
        return not evaluate(f[1],types,constants,predicates,bound,budget)
    if op in ("∀","∃"):
        vals=(evaluate(f[2],types,constants,predicates,{**bound,f[1]:x},budget) for x in types)
        return all(vals) if op=="∀" else any(vals)
    a=evaluate(f[1],types,constants,predicates,bound,budget)
    if op=="∧" and not a:return False
    if op=="∨" and a:return True
    if op=="→" and not a:return True
    b=evaluate(f[2],types,constants,predicates,bound,budget)
    return {"∧":a and b,"∨":a or b,"→":not a or b,"↔":a==b,"⊕":a!=b}[op]

def verdict(premises, conclusion):
    """Enumerate *all nonempty realized unary type sets*, not arbitrary
    domain-size cutoffs. Constants may share a type. Equality-free monadic
    logic cannot observe multiplicity or distinguish co-typed elements.
    Therefore one representative per realized type suffices, even for
    nested quantifiers and mixed free variables under their quantifiers."""
    if len(premises)>16:
        raise Refuse("premise_budget")
    ps=[parse(x) for x in premises];q=parse(conclusion)
    preds=set();consts=set()
    for f in ps+[q]:symbols(f,preds,consts)
    if len(preds)>MAX_PREDS or len(consts)>MAX_CONSTS:
        raise Refuse("independent_symbol_budget")
    if preds&consts:
        raise Refuse("predicate_constant_name_collision")
    names=sorted(consts);bits={p:1<<i for i,p in enumerate(sorted(preds))}
    n=2**len(bits);budget=Budget();positive=negative=None;complete=False
    try:
        # Order smaller carrier sets first: early witnessed two-sided
        # underdetermination is complete regardless of unvisited models.
        for k in range(1,n+1):
            for types in itertools.combinations(range(n),k):
                for values in itertools.product(types,repeat=len(names)):
                    budget.models+=1
                    if budget.models>MAX_MODELS:
                        raise Refuse("independent_model_budget")
                    const=dict(zip(names,values))
                    if not all(evaluate(f,types,const,bits,{},budget) for f in ps):
                        continue
                    side=evaluate(q,types,const,bits,{},budget)
                    witness={"types":list(types),"constants":const}
                    if side and positive is None:positive=witness
                    if not side and negative is None:negative=witness
                    if positive is not None and negative is not None:
                        return {"status":"underdetermined","positive":positive,"negative":negative,
                          "method":"two_witnesses","models":budget.models,"steps":budget.steps}
        complete=True
    except Refuse as e:
        return {"status":"unsupported","reason":str(e),"models":budget.models,"steps":budget.steps}
    assert complete
    status=("inconsistent_premises" if positive is None and negative is None else
            "refuted" if positive is None else "entailed")
    return {"status":status,"positive":positive,"negative":negative,
            "method":"exhaustive_realized_types","models":budget.models,"steps":budget.steps}

if __name__=="__main__":
    # Independently authored toy formula fixtures only; no FOLIO rows used.
    import unittest
    class Test(unittest.TestCase):
        def test_truth(self):
            cases=[
                (["∀x (Bluet(x) → Inlet(x))"],"∀x (Bluet(x) → Inlet(x))","entailed"),
                (["¬Dusk(fern)"],"Dusk(fern)","refuted"),
                (["∃x Glow(x)"],"∀x Glow(x)","underdetermined"),
                (["Glow(fern)","¬Glow(fern)"],"Dusk(fern)","inconsistent_premises"),
                (["∀x (∃y Glow(y) → Glow(x))","∃x Glow(x)"],"∀x Glow(x)","entailed"),
                (["Glow(fern)"],"Glow(moss)","underdetermined"),
                (["∀x ¬Glow(x)"],"∃x Glow(x)","refuted"),
                (["∀x (Glow(x) ⊕ Dusk(x))"],"∀x (Dusk(x) ↔ ¬Glow(x))","entailed"),
                (["∀x (Glow(x) → Dusk(x))"],"∃x Glow(x)","underdetermined"),
                ([],"∀x (Glow(x) ∨ ¬Glow(x))","entailed")]
            for p,q,want in cases:
                self.assertEqual(verdict(p,q)["status"],want)
        def test_refusals(self):
            for q in ["Glow(x,y)","Glow(x)","Glow(nest(fern))","fern=moss",
                      "∀x ∀x Glow(x)","Glow(fern) ⋀ Glow(moss)","Glow(fern)↔Glow(moss)↔Glow(pine)"]:
                with self.assertRaises(Refuse):parse(q)
            with self.assertRaises(Refuse):
                verdict([],"P(aa)∧Q(bb)∧R(cc)∧S(dd)∧T(ee)")
    unittest.main()
