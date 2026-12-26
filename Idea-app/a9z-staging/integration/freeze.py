#!/usr/bin/env python3
"""Future actual A9z candidate freeze. Run only after canonical integration and
prior clean learned graph restore, never against a staged crate.
"""
import argparse
import hashlib
import json
from pathlib import Path
import stat
from teacher import canonical, sha, denominator_manifest
from controls import control_manifest

ROOT = Path(__file__).resolve().parents[3]


def file_sha(path):
    with Path(path).open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def graph_files(root):
    root = Path(root)
    return {p.relative_to(root).as_posix(): [file_sha(p), stat.S_IMODE(p.stat().st_mode)]
            for p in sorted(root.rglob("*")) if p.is_file() and not p.name.endswith(".idea.lock")}


def sources():
    files = []
    rust = ROOT / "Rust-Research"
    files.extend([rust / "Cargo.toml", rust / "Cargo.lock",
                  ROOT / "Idea-app/a9y-compositional-events/audit/postaudit.py",
                  ROOT / "Idea-app/a9y-audit-remediation/postaudit.py"])
    # External authored fixture bytes included by previous Rust regression
    # targets, not merely their include_str! source lines.
    files.extend(ROOT / p for p in (
        "Idea-app/a9t-star-staging/AUTHORED-FIXTURE.json",
        "Idea-app/a9u-constraint-audit/AUTHORED-FIXTURES.json",
        "Idea-app/a9u-constraint-audit/AUTHORED-PRUNE-INVENTORY.json",
        "Idea-app/a9s-composition-audit/FIXTURES.json",
        "Idea-app/a9r-composition-audit/FIXTURES.json",
    ))
    for rel in ("src", "tests", "crates"):
        files.extend(p for p in (rust / rel).rglob("*") if p.is_file() and p.suffix in (".rs", ".toml", ".lock", ".lean", ".css", ".html", ".js", ".json") and "target" not in p.parts)
    for folder in (ROOT / "Idea-app/a9z-staging", ROOT / "Idea-app/a9z-interval-events"):
        files.extend(p for p in folder.rglob("*") if p.is_file() and "target" not in p.parts and p.suffix in (".py", ".md", ".rs", ".toml", ".lock", ".json"))
    return {p.relative_to(ROOT).as_posix(): file_sha(p) for p in sorted(set(files))}


def build_manifest(binary, db, prior_graph_manifest, prior_snapshot_audit, denominator=None):
    binary, db = Path(binary).resolve(), Path(db).resolve()
    assert db.name == "idea.grafeo"
    # Exact pre-adversarial graph physical manifest from actual A9y previous
    # run, not the public seed and never a control-mutated research graph.
    expected = json.loads(Path(prior_graph_manifest).read_text())
    actual = graph_files(db.parent)
    assert expected == actual, "recovered learned graph file/hash/mode differs"
    audit = json.loads(Path(prior_snapshot_audit).read_text())
    assert audit.get("logical_sha256") and audit.get("records"), "missing independently verified prior snapshot logical identity"
    source_files = sources()
    required = ("Rust-Research/src/idea/a9z_interval_core.rs", "Rust-Research/src/idea/a9z_interval_evidence.rs",
                "Rust-Research/src/idea/a9z_interval_store.rs")
    assert all(f in source_files for f in required), "canonical interval integration absent; not an actual candidate"
    return {"schema": "a9z-actual-candidate-freeze-v1", "binary_sha256": file_sha(binary),
            "source_files": source_files, "source_tree_sha256": sha(source_files),
            "graph_physical": actual, "graph_physical_sha256": sha(actual),
            "prior_graph_manifest_sha256": file_sha(prior_graph_manifest),
            "prior_snapshot_audit_sha256": file_sha(prior_snapshot_audit),
            "prior_graph_logical_sha256": audit["logical_sha256"], "prior_graph_records": audit["records"],
            "denominator": denominator or denominator_manifest(full=True), "controls": control_manifest(),
            "resource_bounds": {"raw_tokens": 16, "objects": 4, "clock_max": 20, "witnesses_per_object": 32,
                                "proof_operator_ids": 32, "model_alternatives": 4096, "active_measurement_scenes": 64,
                                "batch": 4096, "a8_mutations": 128, "rpc_bytes": 4 * 1024 * 1024},
            "source_ids": {"a9y": "a9y-actual-factor", "a9x": ["a9x-actual-frame-0", "a9x-actual-frame-1", "a9x-actual-frame-2"]},
            "simulator_only": True, "new_corpus": False, "independent_human_test": False}


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("binary", type=Path)
    p.add_argument("db", type=Path)
    p.add_argument("prior_graph_manifest", type=Path)
    p.add_argument("prior_snapshot_audit", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    manifest = build_manifest(a.binary, a.db, a.prior_graph_manifest, a.prior_snapshot_audit)
    a.output.parent.mkdir(parents=True, exist_ok=True)
    with a.output.open("xb") as f:
        f.write(canonical(manifest))
    print("A9z exact actual candidate frozen", file_sha(a.output), manifest["binary_sha256"], manifest["source_tree_sha256"])
