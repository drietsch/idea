#!/usr/bin/env python3
"""No candidate invocation; bind exact A10b source, private prior setup and graph."""
import argparse, importlib.util, json, sys
from pathlib import Path
from actual_gate import (ROOT,APP,HERE,LEGACY,PLAN,D1_FILE,D2_FILE,SEQ_FILE,load,require,old,validate_design)
from prior import fhash, digest, select_prior, compact

def source_files():
    rust=ROOT/"Rust-Research";paths=[rust/"Cargo.toml",rust/"Cargo.lock"]
    for folder in (rust/"src",rust/"crates",rust/"tests",APP/"a10b-staging",PLAN,
                   APP/"a10-staging",APP/"a10-audit-remediation",APP/"a10-unified-question-preflight",
                   APP/"a9z-staging/integration",APP/"a9z-staging/audit"):
        paths.extend(p for p in folder.rglob("*") if p.is_file() and "target" not in p.parts
                     and "__pycache__" not in p.parts and p.suffix in (".rs",".toml",".lock",".md",".py",".json",".html",".css",".js",".lean"))
    for name in (
      "Idea-app/a9t-star-staging/AUTHORED-FIXTURE.json","Idea-app/a9u-constraint-audit/AUTHORED-FIXTURES.json",
      "Idea-app/a9u-constraint-audit/AUTHORED-PRUNE-INVENTORY.json","Idea-app/a9s-composition-audit/FIXTURES.json",
      "Idea-app/a9r-composition-audit/FIXTURES.json","Idea-app/a9y-audit-remediation/postaudit.py"):
        paths.append(ROOT/name)
    return {p.relative_to(ROOT).as_posix():fhash(p) for p in sorted(set(paths))}

def manifest(binary,db,prior_dir,graph_manifest):
    expected=load(graph_manifest);physical=old.graph_files(db.parent)
    require(expected==physical,"original clean learned graph family differs")
    prior=select_prior(prior_dir);d1=load(D1_FILE);d2=load(D2_FILE);seq=load(SEQ_FILE)["checks"]
    validate_design(prior,d1,d2,seq)
    files=source_files()
    exposure=ROOT/"graph-tools/a10b-root/IDEA-A10b-base-exposure-ledger.json.gz"
    require(fhash(exposure)=="733de8785a5f99e9630796db91706737e356c620cd43708df5b6aa620ebdf6cd","exact prior exposure ledger differs")
    require(any("a10_question_store.rs" in n and n.startswith("Rust-Research/src/") for n in files),"canonical store missing")
    return {"schema":"a10b-exact-actual-candidate-freeze-v1","candidate_predictions_accessed":False,
            "binary_sha256":fhash(binary),"source_files":files,"source_tree_sha256":digest(files),
            "graph_physical":physical,"graph_physical_sha256":digest(physical),
            "clean_graph_manifest_sha256":fhash(graph_manifest),
            "base_exposure_ledger_sha256":fhash(exposure),"private_prior_selection_sha256":digest(prior),"private_prior_archive_hashes":prior["source_hashes"],
            "base_book_logical_sha256":prior["base_book_pin"]["logical_sha256"],
            "C7_exact_book_logical_sha256":prior["c7"]["book_pin"]["logical_sha256"],
            "authored_D1_recipes_sha256":fhash(D1_FILE),"authored_D2_recipes_sha256":fhash(D2_FILE),
            "exact_check_sequence_sha256":fhash(SEQ_FILE),"measured_request_denominator":54,"max_requests":64,
            "simulator_only":True,"independent_human_test":False}

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("binary",type=Path);p.add_argument("db",type=Path);p.add_argument("prior_dir",type=Path)
    p.add_argument("clean_graph_manifest",type=Path);p.add_argument("output",type=Path)
    a=p.parse_args()
    expected=manifest(a.binary,a.db,a.prior_dir,a.clean_graph_manifest)
    with a.output.open("xb") as f:f.write(compact(expected))
    print("A10b exact actual freeze",fhash(a.output),expected["binary_sha256"],expected["source_tree_sha256"])
