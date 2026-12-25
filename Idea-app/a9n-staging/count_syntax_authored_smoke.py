"""Authored registered-prior syntax controls only. Never reads a dataset.
Run with exact immutable root binary, isolated registered graph copy and output.
"""
import argparse, hashlib, json, pathlib, subprocess, time

POSITIVE = [
    "There are two blue circles.",
    "There are 2 blue circles.",
    "There is one yellow square.",
    "There are two blue squares.",
    "There are three circles.",
]
WITHHELD = [
    "There are two blue circles in a box.",
    "There are two blue circles in each box.",
    "There are two blue circles in one of the boxes.",
    "There are about two blue circles.",
    "There are not two blue circles.",
    "There is two blue circles.",
    "Here are two blue circles.",
    "There are two blue boxes.",
    "There are two blue circles?",
    "There are two blue circles in all.",
]
def sha(b):return hashlib.sha256(b).hexdigest()
def jsha(v):return sha(json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode())
def verify(text,c):
    raw=text.encode();projection=c["projection"];construction=c["construction"]
    assert c["candidate_id"]=="natc-"+jsha(projection)
    assert c["construction_id"]=="natc-scope-"+jsha(construction)==projection["construction_id"]
    assert c["scope"]==projection["scope"]==construction["scope"]=="whole_scene"
    assert projection["source_sha256"]==sha(raw) and projection["scope_requires_attestation"] is True
    assert projection["numeric_value_assigned"] is False and projection["joint_parse_verified"] is False
    assert construction["outer_numeric_semantics_supplied"] is False
    span=projection["role_spans"]["operator_span"]
    assert raw[span["start_byte"]:span["end_byte"]]==span["surface"].encode()
    assert sha(span["surface"].encode())==c["opaque_symbol_sha256"]==construction["opaque_symbol_sha256"]
    spans=[x["span"] for x in projection["lexical_evidence"]]
    if projection["terminal_punctuation"] is not None:spans.append(projection["terminal_punctuation"]["span"])
    pos=0
    for s in spans:
        assert raw[pos:s["start_byte"]].decode().strip()=="" and raw[s["start_byte"]:s["end_byte"]]==s["surface"].encode();pos=s["end_byte"]
    assert raw[pos:].decode().strip()==""
    for group in projection["dependency_evidence"]:
        assert group["matching_patterns"]
        for row in group["matching_patterns"]:
            assert row["support"]["document_count"]>=2 and row["pattern_sha256"]==jsha(row["pattern"])
    for token in projection["lexical_evidence"]:
        assert token["readings"] and all(r["support"]["document_count"]>=2 for r in token["readings"])
        for w in token["unadmitted_wrapper_paths"]:assert w["admitted"] is False and 0<w["support"]["document_count"]<2
    assert projection["membership_contract"]=="nlvr_literal_shape_color_v1"

def main():
    p=argparse.ArgumentParser();p.add_argument("binary",type=pathlib.Path);p.add_argument("db",type=pathlib.Path);p.add_argument("output",type=pathlib.Path);a=p.parse_args();a.output.mkdir(exist_ok=False,parents=True)
    binary=a.binary.resolve();db=a.db.resolve();trace=[];begin=time.perf_counter()
    def files():return {str(p.relative_to(db.parent)):sha(p.read_bytes()) for p in db.parent.rglob('*') if p.is_file() and p.relative_to(db.parent).parts[0].startswith(db.name.split('.')[0]+'.') and not p.name.endswith('.idea.lock')}
    before=files()
    def audit():return json.loads(subprocess.run([str(binary),str(db),"snapshot-audit"],capture_output=True,text=True,check=True,timeout=180).stdout)
    initial=audit();proc=subprocess.Popen([str(binary),str(db),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
    def call(op,**kw):
        request={"op":op,**kw};proc.stdin.write(json.dumps(request,ensure_ascii=False)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());trace.append({"request":request,"response":r});assert r["ok"],r.get("error");return r["result"]
    results=[];accepted={};first=None
    try:
        for text in POSITIVE+WITHHELD:
            result=call("nat-count-syntax-propose",sentence=text);n=result["candidate_count"];status=result["status"]
            if status=="syntax_candidates_require_attestation":
                assert text in POSITIVE and n==1;verify(text,result["candidates"][0]);accepted[text]=result["candidates"][0];first=first or (text,result)
            if text in WITHHELD:assert status.startswith("abstain_") and n==0
            results.append({"sentence":text,"status":status,"candidate_count":n,"reason":result.get("reason"),"expected_scope_control":text in WITHHELD})
        if POSITIVE[0] in accepted and POSITIVE[1] in accepted:assert accepted[POSITIVE[0]]["construction_id"]!=accepted[POSITIVE[1]]["construction_id"]
        if POSITIVE[0] in accepted and POSITIVE[3] in accepted:assert accepted[POSITIVE[0]]["construction_id"]==accepted[POSITIVE[3]]["construction_id"]
    finally:proc.stdin.close();assert proc.wait(timeout=120)==0
    assert before==files() and audit()==initial
    if first:
        text,result=first;r=subprocess.run([str(binary),str(db),"nat-count-syntax-propose",text],capture_output=True,text=True,check=True,timeout=180);assert json.loads(r.stdout)==result
    assert before==files() and audit()==initial
    summary={"schema":"authored-a9n-existential-syntax-smoke-v1","binary_sha256":sha(binary.read_bytes()),"elapsed_seconds":time.perf_counter()-begin,"results":results,"positive_controls":len(POSITIVE),"positive_admitted":len(accepted),"scope_or_unsupported_controls_withheld":len(WITHHELD),"exact_cold_candidate_replays":int(first is not None),"physical_files_unchanged":len(before),"graph_records":initial['records'],"graph_logical_sha256":initial['logical_sha256'],"first_admitted_sentence":first[0] if first else None,"first_candidate_id":first[1]["candidates"][0]["candidate_id"] if first else None,"human_labels_seen":0,"corpus_rows_read":0}
    (a.output/"trace.json").write_text(json.dumps(trace,ensure_ascii=False,indent=2));(a.output/"summary.json").write_text(json.dumps(summary,ensure_ascii=False,indent=2));print(json.dumps(summary,ensure_ascii=False,indent=2))

if __name__=="__main__":main()
