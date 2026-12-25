"""Independent Python audit of authored scene-link smoke only (no corpus)."""
import argparse, hashlib, json, pathlib, subprocess, time

def sha(b):return hashlib.sha256(b).hexdigest()
def jsha(v,sort=True):return sha(json.dumps(v,ensure_ascii=False,sort_keys=sort,separators=(',',':')).encode())
def direct(scene,program):
    def attribute(obj,attr):return obj["color" if attr["kind"]=="color" else "type"]==attr["value"]
    if program["kind"]=="box_contains":
        u=[f"box-{i}" for i in range(len(scene))];r=u[:];s=[f"box-{i}" for i,box in enumerate(scene) if any(all(attribute(o,a) for a in program["local_filter"]) for o in box)]
    else:
        members=[(f"box-{i}-object-{j}",o) for i,box in enumerate(scene) for j,o in enumerate(box)]
        u=[k for k,_ in members];r=[k for k,o in members if all(attribute(o,a) for a in program["restrictor"])];s=[k for k,o in members if attribute(o,program["scope"])]
        assert 1<=len(u)<=4
    return {"universe":sorted(u),"restrictor":sorted(r),"scope":sorted(s),"complete_membership":True}

def main():
    p=argparse.ArgumentParser();p.add_argument("binary",type=pathlib.Path);p.add_argument("db",type=pathlib.Path);p.add_argument("canonical_dir",type=pathlib.Path);p.add_argument("trace",type=pathlib.Path);p.add_argument("output",type=pathlib.Path);a=p.parse_args();a.output.mkdir(exist_ok=False,parents=True);begin=time.perf_counter()
    tr=json.loads(a.trace.read_text());proposals={c["candidate_id"]:c for x in tr if x["operation"]=="structured-scene-propose" and x["exit"]==0 for c in x["result"]["candidates"]}
    links=[x for x in tr if x["operation"]=="structured-scene-link" and x["exit"]==0];assert len(links)==2
    for x in links:
        lr=x["request"][0];pr=lr["project_request"];projection=lr["projection_receipt"];g=lr["grounded_receipt"];core=x["result"]["record"]["link"]
        c=proposals[pr["candidate_id"]];assert c["candidate_id"]=="goc-"+jsha(c["projection"]);assert c["construction_id"]=="gop-"+jsha(c["construction"])
        assert projection["source_sha256"]==sha(pr["sentence"].encode())==core["source_sentence_sha256"]
        scene=[[{k:o[k] for k in ("type","color","size","x_loc","y_loc")} for o in b] for b in pr["structured_rep"]]
        assert projection["scene_sha256"]==jsha(scene,sort=False)==core["scene_sha256"]
        assert projection["projection_sha256"]==jsha(c["projection"])==core["syntax_projection_sha256"]
        assert core["scene_projection_receipt_sha256"]==jsha(projection)
        assert projection["world"]==g["evidence"]["world"]==direct(scene,c["projection"]["local_membership_program"])
        assert jsha(projection["world"])==core["world_sha256"]
        assert x["result"]["record_key"]=="structured-scene-link:"+jsha(core)
        assert core["grounded_evidence_sha256"]==g["evidence_sha256"] and core["grounded_record_key"]==g["stored_record_key"]
        assert core["source"]["source_id"]=="authored-scene-dev" and core["source_kind"]=="authored_development_control"
        assert g["evidence"]["judgment"] is None and projection["independent_set_membership_replay"] is True
    old,new=[x["result"]["record"]["link"] for x in links];assert old["supersedes_measurement_id"] is None and new["supersedes_measurement_id"]==old["measurement_id"] and old["source"]==new["source"]
    failed_links=[x for x in tr if x["operation"]=="structured-scene-link" and x["exit"]!=0];assert len(failed_links)==3
    blocked=[x for x in tr if x["operation"]=="grounded-procedural-challenge" and x["exit"]!=0];assert len(blocked)==2
    rels=sorted(str(x.relative_to(a.canonical_dir)) for x in a.canonical_dir.rglob('*') if x.is_file() and not x.name.endswith('.idea.lock'))
    def files():return {rel:sha((a.db.parent/rel).read_bytes()) for rel in rels}
    canonical={rel:sha((a.canonical_dir/rel).read_bytes()) for rel in rels};before=files()
    assert canonical["idea.grafeo"]=="bbf8ec9c3376b04219cf717498fb502f69c347ff2069ad7e9449f5ba449ebe1c"
    assert all(before[k]==v for k,v in canonical.items() if k!="idea.grafeo"),"registered prior companion changed"
    def run(op,*args):
        cli=[str(a.binary.resolve()),str(a.db.resolve()),op]
        for i,v in enumerate(args):
            if isinstance(v,dict):
                path=a.output/f"{op}-{i}-{jsha(v)[:16]}.json";path.write_text(json.dumps(v));cli.append(str(path.resolve()))
            else:cli.append(v)
        r=subprocess.run(cli,capture_output=True,text=True,timeout=180);assert r.returncode==0,(op,r.stderr);return json.loads(r.stdout)
    initial=run("snapshot-audit");replays=[]
    for x in links:
        y=run("structured-scene-verify-link",x["request"][0],x["result"]);assert y["status"]=="verified_exact_stored_scene_link_replay";replays.append(y)
    cid=old["construction_id"];status=run("grounded-procedural-status",cid);assert status["status"]=="withheld_unlinked_structured_scene_provenance" and len(status["missing_structured_scene_links"])==1
    final=run("snapshot-audit");after=files();assert initial==final and before==after
    out={"schema":"authored-scene-link-provenance-audit-v1","elapsed_seconds":time.perf_counter()-begin,"binary_sha256":sha(a.binary.read_bytes()),"direct_independent_scene_membership_replays":len(links),"verified_source_scene_syntax_world_hashes":len(links),"exact_cold_link_replays":len(replays),"duplicate_or_forged_source_link_refusals":len(failed_links),"unlinked_operational_refusals":len(blocked),"graph_records":final["records"],"graph_logical_sha256":final["logical_sha256"],"physical_files_unchanged":len(rels),"physical_files_digest":jsha(after),"canonical_main_sha256":canonical["idea.grafeo"],"canonical_companion_files_unchanged":len(rels)-1,"human_labels_seen":0,"corpus_rows_read":0}
    (a.output/"summary.json").write_text(json.dumps(out,indent=2));print(json.dumps(out,indent=2))

if __name__=="__main__":main()
