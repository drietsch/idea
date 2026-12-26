#!/usr/bin/env python3
"""Prospective G2 freeze. Hashes existing clean G0 and authored source only.
Does not invoke IDEA, observe/teach, query or write any graph.
"""
import argparse,json,hashlib,stat
from pathlib import Path
import teacher as t
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
G1_SHA="89c3b888a132ef6acc261e8bebe15b03d744387460710311d8f340312c1a5b53"
G0_MAIN="9eb18c015c55ed6908d8c7b439f0980fc5108626e5f99c1054998c70671b7662"
G0_LOGICAL="f7d9719853a65169330410f5bcd9cee3403ffae22ce4b13c41bbffa1b1abb379"
PROGRAMS_SHA="2efc2e84e9ea4647f2bcaffb6a4c9e39dca79ac4f492bc2a03f2e44638e055c9"
PHASES=("x0","x1","x2","y","z")
BORROWED=("Idea-app/a9y-audit-remediation/postaudit.py","Idea-app/a9z-staging/integration/instrument.py",
          "Idea-app/a9z-staging/integration/audit.py")
def file_sha(p):
    with Path(p).open("rb")as f:return hashlib.file_digest(f,"sha256").hexdigest()
def graph_files(path):
    path=Path(path);assert path.is_dir()and not path.is_symlink()
    files={}
    for p in path.rglob("*"):
        assert not p.is_symlink(),"no symlinks in clean synthetic graph"
        if p.is_file()and p.name!="idea.grafeo.idea.lock":
            files[p.relative_to(path).as_posix()]=[file_sha(p),stat.S_IMODE(p.stat().st_mode)]
    assert set(files)=={"idea.grafeo"},"new clean graph must have no companions/corpora"
    return files
def source_files():
    rust=ROOT/"Rust-Research";paths=[rust/"Cargo.toml",rust/"Cargo.lock"]
    for folder in ("src","tests","crates"):
        paths.extend(p for p in (rust/folder).rglob("*")if p.is_file()and "target"not in p.parts and p.suffix in (".rs",".toml",".lock",".lean",".html",".js",".css"))
    paths.extend(ROOT/x for x in BORROWED)
    paths.extend(p for p in HERE.rglob("*")if p.is_file()and p.suffix in (".py",".md",".json")and "__pycache__"not in p.parts)
    return {p.relative_to(ROOT).as_posix():file_sha(p)for p in sorted(set(paths))}
def g1check(g1,programs):
    assert file_sha(g1)==G1_SHA and file_sha(programs)==PROGRAMS_SHA
    x=json.loads(Path(g1).read_text());d=json.loads(Path(programs).read_text())
    for k,v in {"prediction_pairs":3060,"invalid_world_pairs":18,"cold_exact_pairs":27,"operators":7,"raw_inventory":9,
                "correction_control":True,"whole_audit":True,"no_clean_g0_write":True,"synthetic_only":True,
                "human_semantics_acquired":False,"partial_score":False,"g0_logical_sha256":G0_LOGICAL}.items():assert x[k]==v,(k,x[k])
    assert len(d["ids"])==9 and set(d["inquiries"])=={f"seed-sim-{i:02}"for i in range(1,7)}
    ids=d["ids"];tables=t.expected_tables(ids);assert len(tables)==len({t.sha(x)for x in tables.values()})==7
    return ids,tables
def manifest(binary,db,g1,programs,denominator):
    ids,tables=g1check(g1,programs);db=Path(db)
    assert db.name=="idea.grafeo"and file_sha(db)==G0_MAIN
    sources=source_files()
    return {"schema":"seed-g2-fresh-actual-freeze-v1","binary_sha256":file_sha(binary),"g1_passed_sha256":G1_SHA,
      "g0_logical_sha256":G0_LOGICAL,"g0_record_count":119,"g0_physical":graph_files(db.parent),
      "programs_sha256":PROGRAMS_SHA,"current_raw_ids":ids,"expected_applicable_tables":tables,
      "expected_exclusions":{"a9j:seed-sim-02":"depends_on_more_than_restrictor_and_intersection_counts",
                             "a9l:"+ids["intersection-nat"]:"not_boolean"},
      "sources":sources,"source_tree_sha256":t.sha(sources),"denominator":denominator,
      "phase_order":PHASES,"max_active_measurements_per_policy":64,"max_batch":4096,
      "source_provenance":"fresh authored synthetic artifacts only, verified G0/G1 no private historical Book reuse",
      "human_semantics_acquired":False,"synthetic_only":True,"acquisition_graph_excludes_heldout_and_adversarial_evidence":True}
def main():
    a=argparse.ArgumentParser()
    for x in ("binary","db","g1","programs","output"):a.add_argument(x,type=Path)
    p=a.parse_args();d=t.denominator()
    m=manifest(p.binary,p.db,p.g1,p.programs,d)
    assert not p.output.exists()
    p.output.parent.mkdir(parents=True,exist_ok=True)
    with p.output.open("xb")as f:f.write(t.canonical(m))
    print("G2 prospective freeze",file_sha(p.output),m["source_tree_sha256"],"no actual execution")
if __name__=="__main__":main()
