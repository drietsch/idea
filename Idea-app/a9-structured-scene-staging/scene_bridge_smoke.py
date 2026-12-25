"""Authored registered-prior controls only; never reads any corpus or benchmark.

Run with the root-pinned immutable app binary and a disposable copy of the
registered prior. Private output includes ephemeral source/scene request data.
Candidate selection is completed before attaching a null development judgment.
"""
import argparse, hashlib, json, pathlib, subprocess, time

AUTHORED = [
    "Every box contains a blue circle.",
    "Some boxes have a circle.",
    "No boxes contain a square.",
    "Every box has a square.",
    "Some circles are blue.",
    "Every square is black.",
    "Every box does not contain a circle.",  # deliberately unsupported
]

def sha(b): return hashlib.sha256(b).hexdigest()
def jsha(v): return sha(json.dumps(v, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode())
def obj(kind, color, x=0): return {"type":kind,"color":color,"size":10,"x_loc":x,"y_loc":0}
SCENE = [[obj("circle", "#0099ff"),obj("square","Black",20)],[],[obj("circle", "Yellow")]]

def main():
    p=argparse.ArgumentParser();p.add_argument("binary",type=pathlib.Path);p.add_argument("db",type=pathlib.Path);p.add_argument("output",type=pathlib.Path);a=p.parse_args()
    a.output.mkdir(parents=True,exist_ok=False); begin=time.perf_counter(); traces=[]
    def run(op,*args,allow_fail=False):
        cli=[str(a.binary.resolve()),str(a.db.resolve()),op]; request=[]
        for i,v in enumerate(args):
            if isinstance(v,dict):
                path=a.output/f"request-{len(traces)}-{i}.json";path.write_text(json.dumps(v,ensure_ascii=False));cli.append(str(path.resolve()));request.append(v)
            else: cli.append(v);request.append(v)
        r=subprocess.run(cli,capture_output=True,text=True,timeout=180);out=None
        if r.returncode==0:out=json.loads(r.stdout)
        traces.append({"operation":op,"request":request,"exit":r.returncode,"result":out,"stderr":r.stderr})
        if not allow_fail:assert r.returncode==0,(op,r.stderr)
        return out
    before=run("snapshot-audit")
    proposals=[]
    for text in AUTHORED:
        result=run("structured-scene-propose",text,"nlvr_v1");proposals.append({"sentence":text,"status":result.get("status"),"candidate_count":len(result.get("candidates",[]))})
        if len(result.get("candidates",[]))==1 and text!=AUTHORED[-1]:
            c=result["candidates"][0];pr={"sentence":text,"source":"nlvr_v1","candidate_id":c["candidate_id"],"structured_rep":SCENE};w=run("structured-scene-project",pr)
            if w["status"]=="conditional_complete_membership_requires_attestation":
                assert w["label_seen"] is False and w["target_operator_selected"] is False
                proposals[-1]["projected"]=True
                # First admissible case, deterministic order. No truth label.
                if not any("link" in x for x in proposals):
                    gr={"sentence":text,"candidate_id":c["candidate_id"],"world":w["world"],"judgment":None,"attestation":{"source_id":"authored-scene-dev","measurement_id":"authored-scene-dev-001","source_kind":"authored_development_control","interpretation_attested":True,"exact_raw_construction_attested":True,"restrictor_scope_membership_attested":True,"complete_world_attested":True},"persist_attested_evidence":True}
                    cid=c["construction_id"]
                    run("grounded-procedural-start",{"sentence":text,"candidate_id":c["candidate_id"],"closed_grammar_domain_attested":True,"persist_construction":True})
                    initial=run("procedural-history",cid)
                    assert run("grounded-procedural-challenge",cid,gr,allow_fail=True) is None
                    assert run("procedural-history",cid)==initial
                    run("grounded-operator-prepare",gr);stored=run("grounded-operator-record",gr)
                    source={"source_id":"authored-scene-dev","source_artifact_sha256":jsha(AUTHORED),"source_license_sha256":sha(b"Authored development control"),"row_id_sha256":sha(b"authored-scene-dev-001"),"group_id_sha256":sha(b"authored-scene-dev-group"),"annotation_sha256":jsha(None)}
                    lr={"project_request":pr,"projection_receipt":w,"grounded_request":gr,"grounded_receipt":stored,"source_provenance":source,"persist_attested_link":True}
                    receipt=run("structured-scene-link",lr);v=run("structured-scene-verify-link",lr,receipt);assert v["status"]=="verified_exact_stored_scene_link_replay"
                    state=run("grounded-procedural-challenge",cid,gr);assert state["operational_history_exactly_grounded"] is True
                    # Forged projection and unpersisted evidence must fail.
                    forged=json.loads(json.dumps(lr));forged["projection_receipt"]["world"]["scope"]=[] if w["world"]["scope"] else w["world"]["universe"]
                    assert run("structured-scene-link",forged,allow_fail=True) is None
                    forged=json.loads(json.dumps(lr));forged["grounded_receipt"]["status"]="exact_syntax_and_attestation_prepared";assert run("structured-scene-link",forged,allow_fail=True) is None
                    # The grounded API permits caller-attested observations,
                    # but the scene link rejects replaying one corpus row as
                    # a new measurement without linked correction lineage.
                    correction=json.loads(json.dumps(lr));correction["grounded_request"]["attestation"]["measurement_id"]="authored-scene-dev-correction";correction["grounded_request"]["supersedes_measurement_id"]="authored-scene-dev-001"
                    correction["grounded_receipt"]=run("grounded-operator-record",correction["grounded_request"])
                    corrected=run("structured-scene-link",correction);assert run("structured-scene-verify-link",correction,corrected)["status"]=="verified_exact_stored_scene_link_replay"
                    state=run("grounded-procedural-challenge",cid,correction["grounded_request"]);assert state["operational_history_exactly_grounded"] is True
                    duplicate=json.loads(json.dumps(lr));duplicate["grounded_request"]["attestation"]["measurement_id"]="authored-scene-dev-duplicate"
                    duplicate["grounded_receipt"]=run("grounded-operator-record",duplicate["grounded_request"])
                    assert run("structured-scene-link",duplicate,allow_fail=True) is None
                    previous=run("procedural-history",cid)
                    assert run("grounded-procedural-challenge",cid,duplicate["grounded_request"],allow_fail=True) is None
                    assert run("procedural-history",cid)==previous
                    state=run("grounded-procedural-status",cid);assert state["status"]=="withheld_unlinked_structured_scene_provenance"
                    proposals[-1]["link"]=receipt["record_key"]
                    proposals[-1]["correction_link"]=corrected["record_key"]
            else:proposals[-1]["projected"]=False
    after=run("snapshot-audit"); summary={"schema":"authored-registered-prior-scene-bridge-smoke-v1","binary_sha256":sha(a.binary.read_bytes()),"elapsed_seconds":time.perf_counter()-begin,"proposals":proposals,"before":before,"after":after,"human_labels_seen":0,"corpus_rows_read":0,"stored_link_count":sum(int("link" in x)+int("correction_link" in x) for x in proposals)}
    (a.output/"trace.json").write_text(json.dumps(traces,ensure_ascii=False,indent=2));(a.output/"summary.json").write_text(json.dumps(summary,ensure_ascii=False,indent=2));print(json.dumps({k:v for k,v in summary.items() if k not in ["before","after"]},indent=2))

if __name__=="__main__":main()
