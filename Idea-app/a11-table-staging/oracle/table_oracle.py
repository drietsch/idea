#!/usr/bin/env python3
"""Candidate-independent authored finite table reference; no dataset loader.

No English parser, no model weights, no network, no Store. Typed operations
derive exact conditional snapshot results and full row/cell witnesses. A
separate SQL compiler/executor is in sql_crosscheck.py.
"""
from datetime import date
import hashlib,json,re
from fractions import Fraction

MAX_ROWS=32;MAX_COLS=8;MAX_NODES=64;MAX_DEPTH=8;MAX_TEXT_BYTES=256;MAX_INT=10**9
TYPES={"int","text","date"}
AGG={"count_rows","count_nonnull","count_distinct","sum","min","max","mean"}
COMPARISONS={"eq","ne","lt","le","gt","ge"}
class Refusal(ValueError):pass

def need(ok,why):
    if not ok:raise Refusal(why)
def fields(x,keys):
    need(type(x)is dict and set(x)==set(keys),"malformed exact field inventory")
def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode("utf-8")
def digest(x):return hashlib.sha256(canonical(x)).hexdigest()
def ident(x):
    need(type(x)is str and re.fullmatch(r"[a-zA-Z0-9_-]{1,80}",x),"invalid typed ID")
    return x
def string(x,maxbytes=MAX_TEXT_BYTES):
    need(type(x)is str,"expected exact string")
    try:n=len(x.encode("utf-8"))
    except UnicodeError:raise Refusal("invalid Unicode scalar text")
    need(n<=maxbytes and not any(ord(c)<32 or 127<=ord(c)<160 for c in x),"out of domain text")
    return x
def scalar(x,expected):
    fields(x,("kind","value"))
    k,v=x["kind"],x["value"]
    if k=="null":
        need(v is None,"explicit null must have null value");return None
    need(expected in TYPES and k==expected,"scalar type mismatch")
    if k=="int":need(type(v)is int and abs(v)<=MAX_INT,"integer outside finite domain")
    elif k=="text":string(v)
    else:
        string(v,10)
        try:d=date.fromisoformat(v)
        except (ValueError,TypeError):raise Refusal("invalid date")
        need(d.isoformat()==v,"noncanonical date")
    return v
def typed(value,kind):
    return {"kind":"null","value":None} if value is None else {"kind":kind,"value":value}
def rational(n,d):
    f=Fraction(n,d);return {"kind":"rational","value":{"numerator":f.numerator,"denominator":f.denominator}}

def validate_table(t):
    fields(t,("schema","source","columns","rows"))
    need(t["schema"]=="idea-a11-authored-table-v1","unsupported table schema")
    s=t["source"];fields(s,("table_id","source_group_id","asset_sha256","rights_status","source_scope","scope_complete"))
    ident(s["table_id"]);ident(s["source_group_id"])
    need(type(s["asset_sha256"])is str and re.fullmatch(r"[a-f0-9]{64}",s["asset_sha256"]),"missing exact asset commitment")
    # This prototype intentionally cannot accept external source data just
    # because a caller says it is licensed. Future real custodian adapter is
    # explicitly out of scope until source eligibility is frozen.
    need(s["rights_status"]=="authored_synthetic_only" and s["source_scope"]=="conditional_snapshot_only","external source admission unavailable")
    need(s["scope_complete"] is True,"source scope incomplete or unverified")
    columns=t["columns"];rows=t["rows"]
    need(type(columns)is list and 0<len(columns)<=MAX_COLS and type(rows)is list and len(rows)<=MAX_ROWS,"finite table cardinality cap")
    c={}
    for col in columns:
        fields(col,("id","type","source_locator"));k=ident(col["id"])
        need(k not in c and col["type"] in TYPES,"invalid or duplicate column")
        string(col["source_locator"]);need(bool(col["source_locator"]),"missing source column locator");c[k]=col["type"]
    rr={}
    locators=set()
    for r in rows:
        fields(r,("id","cells"));rid=ident(r["id"])
        need(rid not in rr and type(r["cells"])is dict and set(r["cells"])==set(c),"missing/extra cell or duplicate row")
        for k,cell in r["cells"].items():
            fields(cell,("value","source_locator"));scalar(cell["value"],c[k]);loc=string(cell["source_locator"])
            need(loc and loc not in locators,"nonunique or absent exact cell source locator");locators.add(loc)
        rr[rid]=r
    return c,rr

def validate_expr(e,cols,depth=0,counter=None):
    if e is None:return
    if counter is None:counter=[0]
    counter[0]+=1
    need(depth<=MAX_DEPTH and counter[0]<=MAX_NODES and type(e)is dict,"predicate depth/node cap")
    op=e.get("op")
    if op in COMPARISONS:
        fields(e,("op","column","literal"));need(e["column"]in cols,"unknown predicate column");scalar(e["literal"],cols[e["column"]])
    elif op in ("is_null","is_not_null"):
        fields(e,("op","column"));need(e["column"]in cols,"unknown null-check column")
    elif op in ("and","or"):
        fields(e,("op","children"));xs=e["children"];need(type(xs)is list and 2<=len(xs)<=8,"boolean arity")
        for x in xs:
            need(x is not None,"null expression child");validate_expr(x,cols,depth+1,counter)
    elif op=="not":
        fields(e,("op","child"));need(e["child"] is not None,"null expression child");validate_expr(e["child"],cols,depth+1,counter)
    else:raise Refusal("unsupported predicate operator")

def validate_query(q,cols):
    need(type(q)is dict,"malformed query")
    op=q.get("op")
    if op=="project":
        fields(q,("op","where","columns","distinct"));need(type(q["distinct"])is bool,"explicit bag/distinct required")
    elif op=="extrema":
        fields(q,("op","where","columns","distinct","key","direction"));need(type(q["distinct"])is bool,"explicit bag/distinct required")
        need(q["key"]in cols and q["direction"]in ("min","max"),"invalid extrema key/direction")
    elif op=="aggregate":
        fields(q,("op","where","function","column"));f=q["function"]
        need(f in AGG,"unsupported aggregate")
        if f=="count_rows":need(q["column"] is None,"row count has no value column")
        else:
            need(q["column"]in cols,"unknown aggregate column")
            if f in ("sum","mean"):need(cols[q["column"]]=="int","sum/mean require exact integer column")
    else:raise Refusal("unsupported table operation")
    if "columns"in q:
        cs=q["columns"];need(type(cs)is list and 1<=len(cs)<=MAX_COLS and len(cs)==len(set(cs)) and all(c in cols for c in cs),"invalid exact projection column inventory")
    validate_expr(q["where"],cols)

def ref_cell(t,r,col):
    c=r["cells"][col]
    return {"table_id":t["source"]["table_id"],"row_id":r["id"],"column_id":col,
            "value":c["value"],"source_locator":c["source_locator"],"cell_sha256":digest(c)}
def read_cell(t,r,col,cols):
    c=r["cells"][col];return scalar(c["value"],cols[col]),ref_cell(t,r,col)

def predicate(t,r,e,cols):
    """Exact Kleene three-valued predicates; evaluate every raw subexpression."""
    if e is None:return True,{"op":"all_rows","value":True}
    op=e["op"]
    if op in COMPARISONS:
        v,c=read_cell(t,r,e["column"],cols);lit=scalar(e["literal"],cols[e["column"]])
        if v is None or lit is None:b=None
        elif op=="eq":b=v==lit
        elif op=="ne":b=v!=lit
        elif op=="lt":b=v<lit
        elif op=="le":b=v<=lit
        elif op=="gt":b=v>lit
        else:b=v>=lit
        return b,{"op":op,"cell":c,"literal":e["literal"],"value":b}
    if op in ("is_null","is_not_null"):
        v,c=read_cell(t,r,e["column"],cols);b=(v is None)==(op=="is_null")
        return b,{"op":op,"cell":c,"value":b}
    if op=="not":
        v,p=predicate(t,r,e["child"],cols);b=None if v is None else not v
        return b,{"op":op,"value":b,"child":p}
    children=[predicate(t,r,x,cols)for x in e["children"]];vs=[v for v,p in children]
    if op=="and":b=False if False in vs else None if None in vs else True
    else:b=True if True in vs else None if None in vs else False
    return b,{"op":op,"value":b,"children":[p for v,p in children]}

def bag(rows,distinct=False):
    # Typed bag canonicalization independent of SQLite physical order.
    # Preserve multiplicity unless DISTINCT explicitly requested.
    by={}
    for row in rows:
        k=canonical(row);by[k]=1 if distinct else by.get(k,0)+1
    return [{"row":json.loads(k),"multiplicity":n}for k,n in sorted(by.items())]

def projected(t,r,cols,query_cols):
    return [ref_cell(t,r,c)["value"] for c in query_cols],[ref_cell(t,r,c)for c in query_cols]

def execute(t,q):
    c,rr=validate_table(t);validate_query(q,c)
    table_sha=digest(t)
    proofs=[];selected=[]
    for r in t["rows"]:
        b,p=predicate(t,r,q["where"],c);yes=b is True
        proofs.append({"row_id":r["id"],"predicate_value":b,"selected":yes,"predicate_proof":p})
        if yes:selected.append(r)
    detail={};op=q["op"];actual=selected
    if op=="extrema":
        key=q["key"];values=[(r,*read_cell(t,r,key,c))for r in selected];non=[v for r,v,p in values if v is not None]
        edge=(min(non) if q["direction"]=="min" else max(non)) if non else None
        actual=[r for r,v,p in values if edge is not None and v==edge]
        detail={"key":key,"direction":q["direction"],"extremum":typed(edge,c[key]),
                "complete_selected_key_cells":[p for r,v,p in values],
                "all_tied_row_ids":[r["id"]for r in actual],"nulls_excluded_from_comparison":True}
    if op in ("project","extrema"):
        pairs=[(r["id"],*projected(t,r,c,q["columns"]))for r in actual]
        result={"kind":"bag","rows":bag([row for rid,row,refs in pairs],q["distinct"])}
        detail["projection_cells"]=[{"row_id":rid,"cells":refs}for rid,row,refs in pairs]
        detail["distinct"]=q["distinct"]
    else:
        f=q["function"];col=q["column"]
        vals=[] if col is None else [read_cell(t,r,col,c) for r in selected]
        non=[v for v,p in vals if v is not None]
        if f=="count_rows":out=typed(len(selected),"int")
        elif f=="count_nonnull":out=typed(len(non),"int")
        elif f=="count_distinct":out=typed(len(set(non)),"int")
        elif f=="sum":out=typed(sum(non) if non else None,"int")
        elif f=="min":out=typed(min(non) if non else None,c[col])
        elif f=="max":out=typed(max(non) if non else None,c[col])
        else:out=rational(sum(non),len(non)) if non else typed(None,"int")
        result={"kind":"scalar","value":out}
        detail={"function":f,"column":col,"complete_operand_cells":[p for v,p in vals],
                "null_operand_count":sum(v is None for v,p in vals),"non_null_operand_count":len(non),
                "complete_selected_row_ids":[r["id"]for r in selected]}
    receipt={"schema":"idea-a11-authored-table-proof-v1","status":"conditional_snapshot_result",
             "table_sha256":table_sha,"source":t["source"],"query":q,
             "complete_row_inventory":[r["id"]for r in t["rows"]],"complete_column_inventory":list(c),
             "complete_predicate_partition":proofs,"selected_row_ids":[r["id"]for r in selected],
             "result_row_ids":[r["id"]for r in actual],"operation_proof":detail,"result":result,
             "world_truth_attested":False,"human_semantics_acquired":False,"writes":0}
    receipt["receipt_sha256"]=digest(receipt)
    return receipt

def verify(t,q,r):
    expected=execute(t,q)
    need(r==expected,"stale, malformed, tampered, or incomplete exact table receipt")
    return {"status":"verified_exact_current_conditional_snapshot_proof","receipt_sha256":r["receipt_sha256"],"world_truth_attested":False}

def attempt(t,q):
    try:return execute(t,q)
    except (Refusal,TypeError,KeyError,ValueError,OverflowError) as e:
        return {"schema":"idea-a11-authored-table-proof-v1","status":"abstain_unsupported_or_incomplete",
                "reason":str(e),"result":None,"world_truth_attested":False,"human_semantics_acquired":False,"writes":0}
