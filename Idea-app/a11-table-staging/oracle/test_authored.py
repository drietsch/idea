#!/usr/bin/env python3
"""Authored toy validation only. No human English, gold SQL or dataset access."""
import copy,json,sys
import itertools as it
from pathlib import Path
from table_oracle import execute,attempt,verify,digest,typed,Refusal,canonical
from sql_crosscheck import crosscheck,mutation_guard_self_test

def table(rows,columns=(("num","int"),("tag","text"))):
    vals=[[typed(v,k)for v,(_,k) in zip(row,columns)] for row in rows]
    return {"schema":"idea-a11-authored-table-v1","source":{"table_id":"toy-table",
       "source_group_id":"authored-example-only","asset_sha256":digest({"columns":columns,"values":vals}),
       "rights_status":"authored_synthetic_only","source_scope":"conditional_snapshot_only","scope_complete":True},
       "columns":[{"id":c,"type":k,"source_locator":f"synthetic/header/{i}"}for i,(c,k) in enumerate(columns)],
       "rows":[{"id":f"row-{i}","cells":{c:{"value":v,"source_locator":f"synthetic/row/{i}/column/{j}"}
         for j,((c,k),v) in enumerate(zip(columns,row))}}for i,row in enumerate(vals)]}
def cmp_(op,c,v,k="int"):return {"op":op,"column":c,"literal":typed(v,k)}
def pred(op,*children):return {"op":op,"children":list(children)} if op!="not" else {"op":"not","child":children[0]}
def project(*cols,where=None,distinct=False):return {"op":"project","where":where,"columns":list(cols),"distinct":distinct}
def agg(f,c=None,where=None):return {"op":"aggregate","where":where,"function":f,"column":c}
def ext(direction,key,*cols,where=None,distinct=False):return {"op":"extrema","where":where,"columns":list(cols),"distinct":distinct,"key":key,"direction":direction}
def check(t,q,expected=None):
    a=execute(t,q);b=crosscheck(t,q)
    assert a["result"]==b["result"],(q,a["result"],b["result"])
    assert verify(t,q,a)["receipt_sha256"]==a["receipt_sha256"]
    if expected is not None:assert a["result"]==expected,(a["result"],expected)
    return a
def sc(v):return {"kind":"scalar","value":v}
def scalar_int(v):return sc(typed(v,"int"))
def scalar_rat(n,d):return sc({"kind":"rational","value":{"numerator":n,"denominator":d}})
def bag_(rows):
    # Test expected row lists independently canonicalized by literal values.
    out={}
    for row in rows:
        k=canonical(row);out[k]=out.get(k,0)+1
    return {"kind":"bag","rows":[{"row":json.loads(k),"multiplicity":n}for k,n in sorted(out.items())]}
def tv(*xs):return [typed(v,k)for k,v in xs]

def authored():
    t=table([(2,"a"),(None,"a"),(2,"a"),(5,"b"),(-3,None)],(("num","int"),("tag","text")))
    queries=[
      (project("num"),bag_([tv(("int",v))for v in (2,None,2,5,-3)])),
      (project("tag",distinct=True),bag_([tv(("text",v))for v in ("a","b",None)])),
      (project("num",where=cmp_("eq","tag","a","text")),bag_([tv(("int",v))for v in (2,None,2)])),
      (agg("count_rows"),scalar_int(5)),
      (agg("count_nonnull","num"),scalar_int(4)),
      (agg("count_distinct","num"),scalar_int(3)),
      (agg("sum","num"),scalar_int(6)),
      (agg("mean","num"),scalar_rat(3,2)),
      (agg("min","num"),scalar_int(-3)),
      (agg("max","num"),scalar_int(5)),
      (agg("count_rows",where=cmp_("gt","num",1)),scalar_int(3)),
      (agg("count_rows",where=cmp_("ne","num",None)),scalar_int(0)),
      (agg("count_rows",where={"op":"is_null","column":"num"}),scalar_int(1)),
      (agg("count_rows",where=pred("not",cmp_("eq","num",2))),scalar_int(2)),
      (agg("count_rows",where=pred("and",cmp_("gt","num",1),cmp_("eq","tag","a","text"))),scalar_int(2)),
      (agg("count_rows",where=pred("or",cmp_("lt","num",0),{"op":"is_null","column":"num"})),scalar_int(2)),
      (ext("min","num","tag"),bag_([tv(("text",None))])),
      (ext("max","num","tag",where=cmp_("eq","tag","a","text")),bag_([tv(("text","a")),tv(("text","a"))])),
      (ext("max","num","tag",where=cmp_("eq","tag","a","text"),distinct=True),bag_([tv(("text","a"))])),
      (ext("max","num","tag",where=cmp_("eq","num",None)),bag_([])),
    ]
    for q,y in queries:check(t,q,y)
    empty=table([])
    for q,y in ((agg("count_rows"),scalar_int(0)),(agg("sum","num"),sc(typed(None,"int"))),(agg("mean","num"),sc(typed(None,"int"))),(ext("max","num","tag"),bag_([]))):check(empty,q,y)
    date_t=table([("2023-02-01","é"),("2025-01-01","z"),(None,"😀"),("2023-02-01","é")],(("day","date"),("tag","text")))
    for q,y in ((agg("min","day"),sc(typed("2023-02-01","date"))),(ext("min","day","tag"),bag_([tv(("text","é")),tv(("text","é"))])),
                (agg("count_rows",where=cmp_("gt","day","2023-12-31","date")),scalar_int(1)),
                (agg("max","tag"),sc(typed("😀","text")))):check(date_t,q,y)
    # Scope/typing cap controls and unverified absent cells must abstain.
    bad=[]
    p=copy.deepcopy(t);p["source"]["scope_complete"]=False;bad.append((p,agg("count_rows")))
    p=copy.deepcopy(t);del p["rows"][0]["cells"]["num"];bad.append((p,agg("count_rows")))
    p=copy.deepcopy(t);p["source"]["rights_status"]="caller_says_licensed";bad.append((p,agg("count_rows")))
    p=copy.deepcopy(t);p["rows"][0]["cells"]["num"]["value"]={"kind":"int","value":True};bad.append((p,agg("count_rows")))
    p=copy.deepcopy(t);p["rows"][1]["cells"]["num"]["source_locator"]=p["rows"][0]["cells"]["num"]["source_locator"];bad.append((p,agg("count_rows")))
    bad += [(t,{"op":"raw_sql","sql":"SELECT * FROM data"}),(t,{"op":"project","columns":["tag"],"distinct":False,"where":{"op":"eq","column":"tag","literal":typed(4,"int")}}),
            (t,{"op":"aggregate","column":"num","where":None,"function":"median"}),(t,{"op":"project","columns":["not-present"],"distinct":False,"where":None})]
    for b,q in bad:
        assert attempt(b,q)["status"]=="abstain_unsupported_or_incomplete"
        try:crosscheck(b,q)
        except (Refusal,KeyError,TypeError,ValueError):pass
        else:raise AssertionError("independent compiler accepted invalid input")
    q=agg("count_rows",where=cmp_("gt","num",0));r=execute(t,q)
    tampered=copy.deepcopy(r);tampered["complete_predicate_partition"].pop();del tampered["receipt_sha256"];tampered["receipt_sha256"]=digest(tampered)
    bad_receipts=[(t,tampered)]
    tampered=copy.deepcopy(r);tampered["complete_predicate_partition"][0]["predicate_proof"]["cell"]["source_locator"]="altered";del tampered["receipt_sha256"];tampered["receipt_sha256"]=digest(tampered);bad_receipts.append((t,tampered))
    changed=copy.deepcopy(t);changed["rows"][0]["cells"]["tag"]["value"]=typed("changed","text");bad_receipts.append((changed,r))
    for tb,rec in bad_receipts:
        try:verify(tb,q,rec)
        except Refusal:pass
        else:raise AssertionError("tampered/stale proof accepted")
    return {"direct_expected_cases":len(queries)+4+4,"refusal_controls":len(bad),"exact_receipt_tamper_controls":len(bad_receipts),
            "sqlite_guard_controls":mutation_guard_self_test()}

def finite_equivalence():
    # Entire prospectively declared finite ordered-row universe; no AST
    # search based on answers. 0..3 rows with nullable integer {0,1} and
    # nullable text {a,b}; 9^0+9^1+9^2+9^3=820. Stable row IDs per position.
    domains=list(it.product((None,0,1),(None,"a","b")))
    Q=[
       agg("count_rows"),
       agg("count_nonnull","num"),
       agg("count_rows",where=cmp_("gt","num",0)),
       agg("count_nonnull","num",where=cmp_("gt","num",0)),
       project("tag",where=pred("not",cmp_("eq","num",0))),
       project("tag",where=cmp_("ne","num",0)),
       ext("max","num","tag"),
       agg("sum","num"),
       agg("mean","num"),
       project("tag",distinct=True),
    ]
    n=0;vectors=[[]for q in Q];counterexample=None
    for size in range(4):
        for rows in it.product(domains,repeat=size):
            t=table(rows);results=[check(t,q)["result"]for q in Q]
            for i,y in enumerate(results):vectors[i].append(digest(y))
            if results[0]!=results[1] and counterexample is None:
                counterexample={"world_index":n,"typed_rows":[list(x)for x in rows],"results":[results[0],results[1]]}
            n+=1
    assert n==820 and vectors[2]==vectors[3] and vectors[4]==vectors[5] and vectors[0]!=vectors[1]
    # One base denotation equality does not imply semantic equivalence.
    base=table([(1,"a")]);assert execute(base,Q[0])["result"]==execute(base,Q[1])["result"]
    return {"finite_worlds":n,"queries_per_world":len(Q),"exact_python_sql_results":n*len(Q),
            "equivalent_pairs_in_declared_domain":[[2,3],[4,5]],
            "base_coincidence_non_equivalent_pair":[0,1],"finite_counterexample":counterexample,
            "behavior_vector_sha256":[digest(v)for v in vectors],"general_equivalence_claim":False}

def main():
    report={"schema":"idea-a11-authored-table-oracle-preflight-v1","actual_dataset_accessed":False,"candidate_invocations":0,
            "actual_store_invocations":0,"human_questions":0,**authored(),**finite_equivalence()}
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=="__main__":main()
