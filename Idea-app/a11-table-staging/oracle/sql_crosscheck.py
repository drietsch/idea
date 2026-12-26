#!/usr/bin/env python3
"""Independent SQL denotation cross-check for fixed authored typed ASTs.

No raw SQL input route. Generates a single SELECT over one isolated in-memory
table, parameterizes values, limits work, prohibits writes/functions/attachments
after initialization. No dataset, model, network or Store access.
"""
import sqlite3
from table_oracle import (validate_table,validate_query,scalar,typed,rational,bag,need,Refusal,digest,MAX_ROWS,MAX_COLS)

CMP={"eq":"=","ne":"<>","lt":"<","le":"<=","gt":">","ge":">="}
FUN={"count_nonnull":"COUNT","count_distinct":"COUNT","sum":"SUM","min":"MIN","max":"MAX"}

def compile_predicate(e,cols,sqlcols):
    if e is None:return "1",[]
    op=e["op"]
    if op in CMP:
        return f'({sqlcols[e["column"]]} {CMP[op]} ?)',[scalar(e["literal"],cols[e["column"]])]
    if op in ("is_null","is_not_null"):
        return f'({sqlcols[e["column"]]} IS {"NOT " if op=="is_not_null" else ""}NULL)',[]
    if op=="not":
        s,p=compile_predicate(e["child"],cols,sqlcols);return f"(NOT {s})",p
    parts=[];params=[]
    for child in e["children"]:
        s,p=compile_predicate(child,cols,sqlcols);parts.append(s);params.extend(p)
    sep=" AND " if op=="and" else " OR "
    return "("+sep.join(parts)+")",params

def compile_query(q,cols,sqlcols):
    predicate,params=compile_predicate(q["where"],cols,sqlcols)
    op=q["op"];base=f" FROM data WHERE {predicate}"
    if op in ("project","extrema"):
        projection=", ".join(sqlcols[k] for k in q["columns"])
        distinct="DISTINCT " if q["distinct"] else ""
        if op=="extrema":
            key=sqlcols[q["key"]];fun="MIN" if q["direction"]=="min" else "MAX"
            # NULL comparison yields no candidate rows when no non-null key.
            base+=f" AND {key} = (SELECT {fun}({key}) FROM data WHERE {predicate})"
            params=params+params
        return f"SELECT {distinct}{projection}{base}",params
    f=q["function"];col=q["column"]
    if f=="count_rows":return "SELECT COUNT(*)"+base,params
    key=sqlcols[col]
    if f=="mean":proj=f"SUM({key}), COUNT({key})"
    elif f=="count_distinct":proj=f"COUNT(DISTINCT {key})"
    else:proj=f"{FUN[f]}({key})"
    return "SELECT "+proj+base,params

def authorizer(action,arg1,arg2,dbname,source):
    if action==sqlite3.SQLITE_SELECT:return sqlite3.SQLITE_OK
    if action==sqlite3.SQLITE_READ and arg1=="data" and (dbname=="main" or (dbname is None and arg2=="")):return sqlite3.SQLITE_OK
    if action==sqlite3.SQLITE_FUNCTION and (arg2 or arg1 or "").lower() in {"count","sum","min","max"}:return sqlite3.SQLITE_OK
    return sqlite3.SQLITE_DENY

def crosscheck(t,q):
    cols,rr=validate_table(t);validate_query(q,cols)
    mapping={k:f"c{i}"for i,k in enumerate(cols)}
    # Fixed identifier grammar independent of raw labels/source cells.
    definitions=", ".join(f"{mapping[k]} {'INTEGER' if kind=='int' else 'TEXT COLLATE BINARY'}"for k,kind in cols.items())
    db=sqlite3.connect(":memory:")
    db.enable_load_extension(False)
    try:
        db.execute(f"CREATE TABLE data (_row_id TEXT PRIMARY KEY, {definitions})")
        for r in t["rows"]:
            values=[r["id"]]+[scalar(r["cells"][k]["value"],kind)for k,kind in cols.items()]
            db.execute("INSERT INTO data VALUES ("+",".join("?"for _ in values)+")",values)
        db.commit()
        before=list(db.execute("SELECT * FROM data ORDER BY _row_id"))
        db.execute("PRAGMA query_only=ON")
        db.set_authorizer(authorizer)
        ticks=[0]
        def progress():
            ticks[0]+=100
            return int(ticks[0]>100000)
        db.set_progress_handler(progress,100)
        sql,params=compile_query(q,cols,mapping)
        rows=list(db.execute(sql,params))
        need(len(rows)<=MAX_ROWS,"SQL result row cap")
        after=list(db.execute("SELECT * FROM data ORDER BY _row_id"))
        need(before==after,"read-only oracle changed finite data")
        if q["op"] in ("project","extrema"):
            out={"kind":"bag","rows":bag([[typed(v,cols[k])for k,v in zip(q["columns"],row)]for row in rows],False)}
        else:
            need(len(rows)==1,"aggregate result cardinality")
            f=q["function"];v=rows[0][0]
            if f=="mean":
                n=rows[0][1];out={"kind":"scalar","value":rational(v,n) if n else typed(None,"int")}
            else:
                kind="int" if f in ("count_rows","count_nonnull","count_distinct","sum") else cols[q["column"]]
                out={"kind":"scalar","value":typed(v,kind)}
        return {"result":out,"sql_generated_from_typed_ast":True,"sql":sql,"bound_params":params,
                "source_table_sha256":digest(t),"sqlite_version":sqlite3.sqlite_version,
                "row_snapshot_unchanged":True,"work_progress_steps":ticks[0],"world_truth_attested":False}
    finally:db.close()

def mutation_guard_self_test():
    db=sqlite3.connect(":memory:");db.execute("CREATE TABLE data (c0 INTEGER)");db.execute("INSERT INTO data VALUES(1)");db.commit()
    db.execute("PRAGMA query_only=ON");db.set_authorizer(authorizer)
    denied=[]
    for sql in ("UPDATE data SET c0=2","DELETE FROM data","CREATE TABLE extra(x)","ATTACH DATABASE ':memory:' AS other","SELECT random()","PRAGMA query_only=OFF"):
        try:db.execute(sql).fetchall()
        except sqlite3.DatabaseError:denied.append(sql.split(" ")[0])
        else:raise AssertionError("unsafe SQLite command accepted")
    assert db.execute("SELECT c0 FROM data").fetchall()==[(1,)]
    db.close();return len(denied)
