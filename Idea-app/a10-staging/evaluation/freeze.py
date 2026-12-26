#!/usr/bin/env python3
"""Exact A10 candidate/graph/source/fixture freeze BEFORE actual outputs."""
import argparse
import json
from pathlib import Path
from design import HERE, ROOT, canonical, sha, file_sha, require
from actual_gate import graph_files


def source_files():
    rust=ROOT/"Rust-Research"
    files=[rust/"Cargo.toml",rust/"Cargo.lock",
           ROOT/"Idea-app/a10-unified-question-preflight/PROSPECTIVE-PLAN.md",
           ROOT/"Idea-app/a10-unified-question-preflight/AUTHORED-RESULTS.json"]
    for folder in ("src","tests","crates"):
        files.extend(p for p in (rust/folder).rglob("*") if p.is_file()and "target" not in p.parts
                     and p.suffix in (".rs",".toml",".lock",".lean",".html",".css",".js",".json"))
    for folder in (ROOT/"Idea-app/a10-staging",ROOT/"Idea-app/a10-unified-question-preflight"):
        files.extend(p for p in folder.rglob("*") if p.is_file()and "target" not in p.parts and "__pycache__" not in p.parts
                     and p.suffix in (".rs",".toml",".lock",".md",".py",".json"))
    for name in (
      "Idea-app/a9t-star-staging/AUTHORED-FIXTURE.json","Idea-app/a9u-constraint-audit/AUTHORED-FIXTURES.json",
      "Idea-app/a9u-constraint-audit/AUTHORED-PRUNE-INVENTORY.json","Idea-app/a9s-composition-audit/FIXTURES.json",
      "Idea-app/a9r-composition-audit/FIXTURES.json","Idea-app/a9y-audit-remediation/postaudit.py",
      "Idea-app/a9z-staging/integration/instrument.py","Idea-app/a9z-staging/integration/audit.py",
      "Idea-app/a9z-staging/audit/evidence_audit.py","Idea-app/a9z-staging/audit/oracle_audit.py","Idea-app/a9z-staging/audit/store_audit.py",
    ):
        files.append(ROOT/name)
    return {p.relative_to(ROOT).as_posix():file_sha(p)for p in sorted(set(files))}


def manifest(binary,db,fixture,clean_graph_manifest):
    expected=json.loads(clean_graph_manifest.read_text())
    actual=graph_files(db.parent)
    require(expected==actual,"exact clean learned graph family differs")
    prior=json.loads(fixture.read_text())
    require(len(prior["prior_cases"])==len(prior["controls"])==12,"prospective denominator changed")
    files=source_files()
    require(any("a10_question_store.rs" in name and name.startswith("Rust-Research/src/")for name in files),"canonical A10 Store integration absent")
    return {"schema":"a10-exact-actual-candidate-freeze-v1","binary_sha256":file_sha(binary),"private_fixture_sha256":file_sha(fixture),
            "clean_graph_manifest_sha256":file_sha(clean_graph_manifest),"graph_physical":actual,"graph_physical_sha256":sha(actual),
            "source_files":files,"source_tree_sha256":sha(files),
            "prior_questions":12,"adverse_controls":12,"measured_a10_request_cap":64,
            "warm_p95_seconds_cap":5,"first_cold_seconds_cap":30,"rss_mib_cap":768,
            "simulator_only":True,"new_corpus":False,"independent_human_test":False}


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("binary",type=Path);p.add_argument("db",type=Path)
    p.add_argument("private_fixture",type=Path);p.add_argument("clean_graph_manifest",type=Path);p.add_argument("output",type=Path)
    a=p.parse_args()
    a.output.parent.mkdir(parents=True,exist_ok=True)
    data=manifest(a.binary,a.db,a.private_fixture,a.clean_graph_manifest)
    with a.output.open("xb")as f:f.write(canonical(data))
    print("A10 exact actual freeze",file_sha(a.output),data["binary_sha256"],data["source_tree_sha256"])
