#!/usr/bin/env python3
"""Commit the exact candidate binary, authored inputs and pristine v7q clone.

Run this after the final candidate is built, before executing the Store or
sending any A9y measurement/holdout request. The driver requires this file and
recomputes every commitment before opening the actual CLI.
"""
import argparse
import hashlib
import json
from pathlib import Path
import stat

from teacher import canonical, digest, denominator_manifest

ROOT = Path(__file__).resolve().parents[3]
PILOT = ROOT / "Idea-app/a9y-compositional-events"
GRAPH_MANIFEST = ROOT / "graph-tools/a9x-root/LEARNED-V7Q-MANIFEST.json"
MANIFEST_SHA256 = "7d683924a9dd348669be6a860e55af17c1185a2c8220329e766439e899ce04a5"


def file_sha(path):
    with Path(path).open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def graph_files(root):
    # Exclude only the cooperative Store lock, never an arbitrary suffix.
    root = Path(root)
    return {
        p.relative_to(root).as_posix(): [file_sha(p), stat.S_IMODE(p.stat().st_mode)]
        for p in sorted(root.rglob("*")) if p.is_file() and not p.name.endswith(".idea.lock")
    }


def source_files():
    files = []
    rust = ROOT / "Rust-Research"
    for p in (rust / "Cargo.toml", rust / "Cargo.lock"):
        files.append(p)
    for folder in ("src", "tests", "crates"):
        files.extend(p for p in (rust / folder).rglob("*") if p.is_file() and p.suffix in (".rs", ".toml", ".lock", ".lean", ".html", ".js", ".css"))
    for p in PILOT.rglob("*"):
        if p.is_file() and p.suffix in (".py", ".md", ".json"):
            files.append(p)
    return {p.relative_to(ROOT).as_posix(): file_sha(p) for p in sorted(set(files))}


def build_manifest(binary, db):
    binary, db = Path(binary).resolve(), Path(db).resolve()
    assert file_sha(GRAPH_MANIFEST) == MANIFEST_SHA256, "learned v7q manifest not exact"
    base = json.loads(GRAPH_MANIFEST.read_text())
    actual = graph_files(db.parent)
    assert db.name == "idea.grafeo", "pilot uses exact v7q DB name"
    assert actual == base["physical_graph_and_companion_file_hash_mode"], "DB is not exact clean learned-v7q state"
    sources = source_files()
    return {
        "schema": "a9y-actual-candidate-freeze-v1",
        "binary_sha256": file_sha(binary),
        "sources": sources, "source_tree_sha256": digest(sources),
        "graph_physical": actual, "graph_physical_sha256": digest(actual),
        "v7q_manifest_sha256": MANIFEST_SHA256,
        "v7q_logical_sha256": base["logical_sha256"], "v7q_records": base["records"],
        "denominator": denominator_manifest(),
        "scope": "authored point-scene simulation; no external human test",
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("binary", type=Path)
    p.add_argument("disposable_db", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    manifest = build_manifest(a.binary, a.disposable_db)
    a.output.parent.mkdir(parents=True, exist_ok=True)
    with a.output.open("xb") as f:
        f.write(canonical(manifest))
    print("A9y frozen exact candidate", file_sha(a.output), "binary", manifest["binary_sha256"], "source tree", manifest["source_tree_sha256"])
