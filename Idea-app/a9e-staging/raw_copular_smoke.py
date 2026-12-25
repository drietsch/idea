#!/usr/bin/env python3
"""Authored development-only smoke through real registered-prior IDEA CLI."""
import argparse, hashlib, json, pathlib, subprocess, time, sys

TEXTS = [
    "Every pilot is an artist.",
    "All pilots are artists.",
    "No poets are builders.",
    "Some artists are poets.",
    "Some artists are not builders.",
    "Every poet is not a builder.",
    "A pilot is an artist.",
    "Every pilot is an artist and a painter.",
    "Every artist is a painter.",
    " Every  pilot is an artist. ",
]
REFINED_TEXTS = [
    "Every dog is an animal.",
    "Every animal is a creature.",
    "All dogs are animals.",
    "Some dogs are animals.",
    "No dogs are animals.",
    "Some dogs are not animals.",
]
DIAGNOSTIC_TEXTS = [
    "No pilots are artists.",
    "Some pilots are artists.",
    "Some pilots are not artists.",
    "Every animal is a person.",
    "Every dog is a person.",
    "Every animal is a dog.",
]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def audit(binary, db):
    x=json.loads(subprocess.run([str(binary),str(db),"snapshot-audit"],check=True,capture_output=True,text=True).stdout)
    return {k:x[k] for k in ["records","logical_sha256"]}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--binary",required=True,type=pathlib.Path)
    p.add_argument("--db",required=True,type=pathlib.Path,help="disposable copy, never canonical research graph")
    p.add_argument("--out",required=True,type=pathlib.Path,help="fresh private evidence directory")
    p.add_argument("--phase",choices=["initial","refined","diagnostic"],default="initial")
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False)
    b=a.binary.resolve();db=a.db.resolve()
    before=sha(db);binary_sha=sha(b);base=audit(b,db);started=time.monotonic()
    proc=subprocess.Popen([str(b),str(db),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
    trace=[]
    def api(op,**args):
        req={"op":op,**args};proc.stdin.write(json.dumps(req,ensure_ascii=False)+"\n");proc.stdin.flush()
        line=proc.stdout.readline()
        if not line:raise RuntimeError("empty IDEA response")
        res=json.loads(line);trace.append({"request":req,"response":res})
        if not res["ok"]:raise RuntimeError(res.get("error"))
        return res["result"]
    try:
        rows=[]
        controls=([TEXTS[1],REFINED_TEXTS[0]]+DIAGNOSTIC_TEXTS) if a.phase=="diagnostic" else TEXTS+(REFINED_TEXTS if a.phase=="refined" else [])
        for text in controls:
            x=api("a9e-logic-propose",sentence=text);c=x["compilation"]
            s=c["conclusion_candidates"][0] if c["conclusion_candidates"] else {}
            rows.append({"text":text,"status":x["status"],"language_status":c["language_status"],
                         "reason":s.get("reason",c.get("reason")),"candidates":len(s.get("candidates",[]))})
            print(json.dumps(rows[-1],ensure_ascii=False),file=sys.stderr,flush=True)
        # A controlled explicit proof attempt on a same-form pair, without
        # removing premises or altering source to obtain a preferred outcome.
        tests=[
            {"premises":[TEXTS[0]],"conclusion":TEXTS[6],"mode":"controlled_literal_v1"},
            {"premises":[TEXTS[0],TEXTS[8]],"conclusion":TEXTS[0],"mode":"controlled_literal_v1"},
            {"premises":[TEXTS[0]],"conclusion":TEXTS[0],"mode":"controlled_literal_v1"},
        ]
        if a.phase=="refined":
            u,chain,pl,exist,no,neg=REFINED_TEXTS
            tests.extend([
                {"premises":[TEXTS[1]],"conclusion":TEXTS[1],"mode":"controlled_literal_v1"},
                {"premises":[u],"conclusion":exist,"mode":"controlled_literal_v1"},
                {"premises":[u],"conclusion":pl,"mode":"controlled_literal_v1"},
                {"premises":[exist],"conclusion":no,"mode":"controlled_literal_v1"},
                {"premises":[no,exist],"conclusion":pl,"mode":"controlled_literal_v1"},
                {"premises":[neg],"conclusion":pl,"mode":"controlled_literal_v1"},
                {"premises":[u,chain],"conclusion":u,"mode":"controlled_literal_v1"},
            ])
        elif a.phase=="diagnostic":
            no,exist,neg,chain,concl,inverse=DIAGNOSTIC_TEXTS
            u=REFINED_TEXTS[0];pl=TEXTS[1]
            tests=[
                {"premises":[pl],"conclusion":exist,"mode":"controlled_literal_v1"},
                {"premises":[no],"conclusion":exist,"mode":"controlled_literal_v1"},
                {"premises":[exist],"conclusion":no,"mode":"controlled_literal_v1"},
                {"premises":[no,exist],"conclusion":pl,"mode":"controlled_literal_v1"},
                {"premises":[u,chain],"conclusion":concl,"mode":"controlled_literal_v1"},
                {"premises":[u],"conclusion":inverse,"mode":"controlled_literal_v1"},
                {"premises":[neg],"conclusion":pl,"mode":"controlled_literal_v1"},
            ]
        inference=[]
        for req in tests:
            if a.phase=="diagnostic":
                accepted={r["text"] for r in rows if r["language_status"]=="controlled_candidate"}
                if not set(req["premises"]+[req["conclusion"]])<=accepted:
                    info={"request":req,"status":"diagnostic_inference_not_run_due_to_prior_nonadmission","formal_status":None}
                    inference.append(info);print(json.dumps(info,ensure_ascii=False),file=sys.stderr,flush=True);continue
            x=api("a9e-logic-infer",request=req)
            info={"request":req,"status":x["status"],"formal_status":x["formal_status"],"language_status":x["compilation"]["language_status"]}
            if x["formal_result"] is not None:
                v=api("a9e-logic-verify-english",request=req,receipt=x);info["verification"]=v
            inference.append(info)
            print(json.dumps({k:v for k,v in info.items() if k!="verification"},ensure_ascii=False),file=sys.stderr,flush=True)
        proc.stdin.close();assert proc.wait()==0
    finally:
        if proc.poll() is None:proc.kill();proc.wait()
        (a.out/"trace-private.json").write_text(json.dumps(trace,ensure_ascii=False,indent=2)+"\n")
    after=sha(db);end=audit(b,db)
    result={"authored_development_only":True,"new_independent_evaluation":False,"phase":a.phase,"binary_sha256":binary_sha,
            "before_logical":base,"after_logical":end,"before_physical_sha256":before,"after_physical_sha256":after,
            "logical_unchanged":base==end,"physical_unchanged":before==after,"wall_seconds":round(time.monotonic()-started,3),
            "proposals":rows,"inference":inference}
    assert base==end and before==after, "read-only smoke changed graph"
    (a.out/"summary.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
    print(json.dumps(result,ensure_ascii=False,indent=2))

if __name__=="__main__":main()
