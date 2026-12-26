#!/usr/bin/env python3
"""Authored SQL-token-to-typed AST adapter prototype.

This intentionally does not parse real SQuALL records, execute raw SQL, infer
literal values from human question text, or supply gold to any English parser.
Actual dataset schema/conversion must be independently reviewed after intake.
The toy token grammar demonstrates a lossless, bounded translation boundary.
"""
from table_oracle import Refusal,need,fields,validate_table,validate_query,digest,typed,scalar

MAX_TOKENS=128
CMP={"=":"eq","!=":"ne","<>":"ne","<":"lt","<=":"le",">":"gt",">=":"ge"}

class Parser:
    def __init__(self,tokens,cols,table_id):
        need(type(tokens)is list and 0<len(tokens)<=MAX_TOKENS,"gold token transport cap")
        self.ts=tokens;self.i=0;self.cols=cols;self.table=table_id
        for t in tokens:
            fields(t,("kind","value"))
            k=t["kind"]
            need(k in ("Keyword","Column","Literal","Table","Symbol"),"unsupported authored token type")
            if k=="Literal":need(type(t["value"])is dict,"malformed typed literal")
            else:need(type(t["value"])is str and len(t["value"])<=80,"malformed token")
    def peek(self,k=None,v=None):
        if self.i>=len(self.ts):return False
        t=self.ts[self.i];return (k is None or t["kind"]==k) and (v is None or t["value"]==v)
    def take(self,k=None,v=None):
        need(self.peek(k,v),"unexpected or missing gold token")
        t=self.ts[self.i];self.i+=1;return t["value"]
    def col(self):
        c=self.take("Column");need(c in self.cols,"ungrounded gold column token");return c
    def expression(self):
        vals=[self.conjunction()]
        while self.peek("Keyword","OR"):
            self.take("Keyword","OR");vals.append(self.conjunction())
        return vals[0] if len(vals)==1 else {"op":"or","children":vals}
    def conjunction(self):
        vals=[self.atom()]
        while self.peek("Keyword","AND"):
            self.take("Keyword","AND");vals.append(self.atom())
        return vals[0] if len(vals)==1 else {"op":"and","children":vals}
    def atom(self):
        if self.peek("Keyword","NOT"):
            self.take("Keyword","NOT");return {"op":"not","child":self.atom()}
        if self.peek("Symbol","("):
            self.take("Symbol","(");e=self.expression();self.take("Symbol",")");return e
        c=self.col()
        if self.peek("Keyword","IS"):
            self.take("Keyword","IS");op="is_null"
            if self.peek("Keyword","NOT"):self.take("Keyword","NOT");op="is_not_null"
            self.take("Keyword","NULL");return {"op":op,"column":c}
        sym=self.take("Symbol");need(sym in CMP,"unsupported comparison")
        v=self.take("Literal");scalar(v,self.cols[c]);return {"op":CMP[sym],"column":c,"literal":v}
    def query(self):
        self.take("Keyword","SELECT")
        distinct=False
        if self.peek("Keyword","DISTINCT"):self.take("Keyword","DISTINCT");distinct=True
        if self.peek("Keyword") and self.ts[self.i]["value"]in ("COUNT","SUM","MIN","MAX","AVG"):
            need(not distinct,"ambiguous outer DISTINCT aggregate")
            fun=self.take("Keyword");self.take("Symbol","(")
            if fun=="COUNT" and self.peek("Symbol","*"):
                self.take("Symbol","*");f="count_rows";c=None
            else:
                inner_distinct=False
                if self.peek("Keyword","DISTINCT"):
                    self.take("Keyword","DISTINCT");inner_distinct=True
                c=self.col()
                need(not inner_distinct or fun=="COUNT","unsupported distinct aggregate")
                f=("count_distinct" if inner_distinct else "count_nonnull") if fun=="COUNT" else {"SUM":"sum","MIN":"min","MAX":"max","AVG":"mean"}[fun]
            self.take("Symbol",")");out={"op":"aggregate","function":f,"column":c,"where":None}
        else:
            cs=[self.col()]
            while self.peek("Symbol",","):self.take("Symbol",",");cs.append(self.col())
            out={"op":"project","columns":cs,"distinct":distinct,"where":None}
        self.take("Keyword","FROM");need(self.take("Table")==self.table,"unverified selected table")
        if self.peek("Keyword","WHERE"):
            self.take("Keyword","WHERE");out["where"]=self.expression()
        need(self.i==len(self.ts),"unconsumed/unsupported SQL token suffix")
        return out

def translate_authored(table,packet):
    fields(packet,("schema","authored_synthetic_only","tokens"))
    need(packet["schema"]=="idea-a11-authored-gold-tokens-v1" and packet["authored_synthetic_only"] is True,
         "real SQuALL gold adapter not installed")
    cols,_=validate_table(table);ast=Parser(packet["tokens"],cols,table["source"]["table_id"]).query();validate_query(ast,cols)
    return {"schema":"idea-a11-authored-gold-translation-v1","token_inventory_sha256":digest(packet["tokens"]),
            "token_count":len(packet["tokens"]),"all_tokens_consumed":True,"typed_ast":ast,
            "actual_dataset_accessed":False,"gold_human_semantics_claimed":False}
