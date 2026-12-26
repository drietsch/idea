#!/usr/bin/env python3
"""Actual Store replay of a SEPARATE authored identity regression after A9z.

No global phase candidate, source, teacher, hypothesis, policy, or denominator
is edited. Verify the completed main gate and exact candidate/clean graph,
clone the clean graph, use its existing active source policy, append only the
four authored scene ledgers and explicit scope corrections, and log every
actual answer/receipt. Never run this script before the main gate completes.
"""
import argparse
import copy
import json
from pathlib import Path
import shutil
import subprocess
import sys

from fixture import (HERE, INTEGRATION, HOLD, ROLES, INTERVAL, HISTORIES, trajectories,
                     raw_witness_identity, cases, freeze_design, expect, file_sha)
from teacher import canonical, sha
from instrument import compare_actual_scene, project_independent
from actual_store import Client, INQUIRY, ingest, apply, verify
from audit import audit_physical, raw_receipt_hash
from freeze import graph_files


def persist(path, value):
    with path.open("xb") as f:
        f.write(canonical(value))


def gate_inputs(binary, learned_db, root, post_audit):
    summary = json.loads((root / "SUMMARY.json").read_text())
    audit_result = json.loads(post_audit.read_text())
    expect(summary["finite_gate_pass"] is True and summary["actual_physical_gate_pass"] is True,
           "main A9z artifact did not pass actual finite and physical gates")
    expect(summary["finite_denominator"] == summary["finite_correct"] == summary["finite_answered"] == 4284720
           and summary["finite_wrong_answered"] == 0, "main typed denominator incomplete")
    expect(summary["actual_A8_heldout_count"] == summary["actual_A8_heldout_correct"] == 24,
           "main actual scene denominator incomplete")
    expect(summary["learned_private_copy"]["cold_receipts_exact"] == 24, "main exact learned graph cold gate missing")
    expect(audit_result["all_finite_rows"] == audit_result["finite_correct"] == audit_result["finite_answered"] == 4284720
           and audit_result["finite_wrong_answered"] == 0, "independent main finite audit incomplete")
    expect(audit_result["actual_A8_observed"] == audit_result["actual_A8_correct"] == audit_result["cold_exact_receipts"] == 24,
           "independent main actual/cold replay incomplete")
    frozen = json.loads((root / "FROZEN-ACTUAL.json").read_text())
    expect(file_sha(binary) == frozen["binary_sha256"], "binary differs from exact main A9z candidate")
    expect(file_sha(root / "FROZEN-ACTUAL.json") == summary["actual_candidate_sha256"],
           "main candidate-freeze identity differs")
    expected = json.loads((root / "LEARNED-GRAPH-MANIFEST.json").read_text())
    expect(graph_files(learned_db.parent) == expected, "source is not exact preadversarial learned graph")
    snapshot = json.loads((root / "LEARNED-SNAPSHOT-AUDIT.json").read_text())
    expect(snapshot["logical_sha256"] == summary["learned_private_copy"]["logical_sha256"]
           and snapshot["records"] == summary["learned_private_copy"]["records"], "main learned logical identity differs")
    acquired = json.loads((root / "ACQUISITION-FREEZE.json").read_text())["active"]
    expect(file_sha(root / "ACQUISITION-FREEZE.json") == summary["activation_freeze_sha256"],
           "main acquired policy digest differs")
    report = {"main_candidate_sha256": summary["actual_candidate_sha256"], "main_binary_sha256": file_sha(binary),
              "main_summary_sha256": file_sha(root / "SUMMARY.json"), "main_post_audit_sha256": file_sha(post_audit),
              "learned_logical_sha256": snapshot["logical_sha256"], "learned_records": snapshot["records"],
              "learned_graph_manifest_sha256": file_sha(root / "LEARNED-GRAPH-MANIFEST.json"),
              "main_a9z_policy_root_sha256": acquired["root_sha256"], "main_a9z_policy_history_sha256": acquired["history_sha256"],
              "main_a9z_policy_activation_version": acquired["activation"]["version"]}
    return report, expected, acquired


def actual_scope_witness_roles(scene, role_map):
    objects = set(role_map.values())
    expect(set(scene["manifest"]["objects"]) == objects and len(objects) == 3, "projected objects not the exact three stable roles")
    expect(all(set(cells) == objects and all(cells.values()) for cells in scene["membership"].values()),
           "explicit class membership changed")
    reverse = {obj: role for role, obj in role_map.items()}
    witnesses = []
    for obj, record in scene["objects"].items():
        for w in record["witnesses"]:
            ref = w["record"]
            expect(ref["event"]["agent"] == obj, "transition evidence attached to a different object")
            witnesses.append((reverse[obj], w["time"], w["to"], ref["record_id"], ref["artifact_digest"]))
    return sorted(witnesses, key=lambda x: (x[1], x[0]))


def verify_matched_scene(scene, case):
    actual = actual_scope_witness_roles(scene, case["role_map"])
    expected = sorted(((role, t, toward) for role in ROLES for t, toward in HISTORIES[case["history"]][role]),
                      key=lambda x: (x[1], x[0]))
    expect([x[:3] for x in actual] == expected, "actual transition identity/time/direction inventory differs")
    # Ground actual object-level full trajectories where exact in-scope
    # coverage is present, and independently compare each tick to the authored
    # state path. No inference solely from sparse point occupancy.
    ts = trajectories(case["history"])
    normalized = {}
    a, b = INTERVAL
    for role, obj in case["role_map"].items():
        row = scene["objects"][obj]
        coverage = row["certificates"]
        expect(bool(coverage) == (role in case["coverage_roles"]), "actual member coverage presence differs")
        if coverage:
            expect(len(coverage) == 1, "unexpected extra coverage reference")
            state = coverage[0]["start_site"]
            reconstructed = {a: state}
            directed = {w["time"]: w for w in row["witnesses"]}
            for t in range(a + 1, b + 1):
                if t in directed:
                    w = directed[t]
                    expect(w["from"] is state, "complete raw trajectory discontinuity")
                    state = w["to"]
                reconstructed[t] = state
            expect(state is coverage[0]["end_site"], "certificate endpoint differs")
            expected_states = {t: ts[role]["states"][t] for t in range(a, b + 1)}
            expect(reconstructed == expected_states, "complete per-object history not exact")
            normalized[role] = list(reconstructed.values())
    return {"role_witnesses": actual, "covered_role_state_traces": normalized}


def verify_member_support(result, case, scene, policy):
    raw = result["raw"]
    models, alive, ops = policy["source_models"], policy["learning"]["alive"], policy["operators"]
    expect(result["source_pin_sha256"] == sha(policy["source_pin"])
           and result["root_sha256"] == policy["root_sha256"]
           and result["history_sha256"] == policy["history_sha256"]
           and result["activation_version"] == policy["activation"]["version"],
           "query did not use exact main active policy")
    expected = audit_physical(result, raw, scene, models, alive, ops)
    expect(expected is case["expected_answers"][HOLD.index(raw)], "independent actual aggregate proof differs")
    expect(len(result["groundings"]) == 1 and len(result["binding_inventory"]["hits"]) == 3,
           "raw interval syntax did not bind one exact class/place/window")
    evaluation = result["groundings"][0]["evaluation"]
    expect(evaluation is not None, "valid physical scope had no interpretation evaluation")
    rows = evaluation["interpretation_evaluations"]
    expect(len(rows) == len(alive) and len(rows) > 0, "lost a raw source model interpretation")
    roles_by_object = {v: k for k, v in case["role_map"].items()}
    refs = {e["id"]: e for e in scene["evidence"]}
    proof_rows = []
    for row in rows:
        expect(len(row["members"]) == 3 and {m["object_id"] for m in row["members"]} == set(roles_by_object),
               "model proof changed restrictor identity or size")
        labels = {}
        for member in row["members"]:
            obj = member["object_id"]
            role = roles_by_object[obj]
            label = member["value"]
            labels[role] = label
            supports = member["supporting_witnesses"]
            expect(len(set(supports)) == len(supports), "duplicate support witness")
            expect(all(refs[x]["event"]["agent"] == obj for x in supports), "cross-object transition support")
            if label is True:
                expect(role == "A" and case["history"] == "L", "false stable-object return")
                support_events = [refs[x]["event"] for x in supports]
                expect([e["time"] for e in support_events] == ["tick-14", "tick-16"]
                       and [e["theme"] for e in support_events] == ["north-site", "other-site"]
                       and [e["recipient"] for e in support_events] == ["other-site", "north-site"],
                       "positive return receipt does not bind exact ordered leave/entry witnesses of A")
                expect(member["supporting_coverage"] is None, "positive evidence incorrectly requires certificate")
            elif label is False:
                coverage = member["supporting_coverage"]
                expect(coverage is not None and refs[coverage]["event"]["agent"] == obj
                       and refs[coverage]["truth"] == "Negative" and refs[coverage]["extent"] == "FullNegativeCoverage"
                       and refs[coverage]["locator"] == "complete-log", "negative predicate lacks own exact completeness certificate")
            else:
                expect(member["supporting_coverage"] is None, "absence of witnessed pair treated as covered negative")
            proof_rows.append({"role": role, "object_id": obj, "value": label, "witness_ids": supports,
                               "coverage_id": member["supporting_coverage"]})
        expect(labels == case["expected_roles"], "qualifying per-role truth set differs")
    return proof_rows


def clone_clean(binary, learned_db, destination, graph_expected, provenance):
    expect(not destination.exists(), "clone path already exists")
    shutil.copytree(learned_db.parent, destination, ignore=shutil.ignore_patterns("*.idea.lock"))
    expect(graph_files(destination) == graph_expected, "exact clean graph copy differs")
    new_db = destination / learned_db.name
    audit = subprocess.run([str(binary), str(new_db), "snapshot-audit"], check=True, capture_output=True, timeout=300)
    snapshot = json.loads(audit.stdout)
    expect(snapshot["logical_sha256"] == provenance["learned_logical_sha256"] and snapshot["records"] == provenance["learned_records"],
           "cold cloned learned graph logical audit differs")
    expect(graph_files(destination) == graph_expected, "cold read changed nonlock files")
    return new_db


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("learned_db", type=Path)
    parser.add_argument("main_gate_dir", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--main-post-audit", required=True, type=Path)
    parser.add_argument("--design-freeze", required=True, type=Path)
    parser.add_argument("--execute-post-gate", action="store_true")
    args = parser.parse_args()
    expect(args.execute_post_gate, "post-gate execution flag absent")
    binary, learned_db, main_dir, out = (x.resolve() for x in (args.binary, args.learned_db, args.main_gate_dir, args.out))
    expect(learned_db.name == "idea.grafeo" and not out.exists() and out not in learned_db.parent.parents
           and learned_db.parent not in out.parents and learned_db.parent != out,
           "must use an independent fresh private branch")
    separate = json.loads(args.design_freeze.read_text())
    expect(canonical(separate) == canonical(freeze_design()), "separate authored fixture or reused source changed after freeze")
    provenance, expected_graph, exact_policy = gate_inputs(binary, learned_db, main_dir, args.main_post_audit)
    out.mkdir(parents=True)
    persist(out / "FROZEN-SEPARATE-DESIGN.json", separate)
    persist(out / "MAIN-GATE-PIN.json", provenance)
    db = clone_clean(binary, learned_db, out / "graph", expected_graph, provenance)
    client = Client(binary, db, out / "actual")
    history = {}
    phase_rows = []
    try:
        prior = client.call("a9z-status", id=INQUIRY)
        expect(prior == exact_policy and prior["status"] == "active_conditional_behavior", "clean graph active policy not exact previous gate")
        # No a9z-start/observe/challenge/activate or evidence mutation of any
        # previous source policy; use exactly the admitted active hypotheses.
        persist(out / "EXACT-REUSED-ACTIVE-POLICY.json", prior)
        for case in cases():
            r = case["recipe"]
            previous = history.get(r.identity)
            if previous is None:
                scene = ingest(client, r, projected_valid=case["valid_projection"])
            else:
                old_count = previous["mutation_count"]
                expect(previous["raw_witness_identity"] == raw_witness_identity(r), "stable transition records changed")
                delta = r.mutations[old_count:]
                expect(bool(delta), "no new actual evidence change")
                if all(m["op"] in ("source", "observe") for m in delta):
                    scene = ingest(client, r, since=old_count, projected_valid=case["valid_projection"])
                else:
                    expect(len(delta) == 1 and delta[0]["op"] == "correct", "unexpected stage mutation type/count")
                    actual_view = client.call("evidence-apply", id=r.identity, mutation=delta[0])
                    r.compare_actual_view(actual_view)
                    result = client.call("a9z-scene", expect="ok" if case["valid_projection"] else "reject",
                                         ledger=r.identity, world=r.identity)
                    if case["valid_projection"]:
                        scene = compare_actual_scene(r, result)
                    else:
                        scene = None
                        try:
                            project_independent(r)
                        except (AssertionError, KeyError, ValueError):
                            pass
                        else:
                            raise AssertionError("independent stale certificate did not refuse")
                for raw, old in zip(HOLD, previous["receipts"]):
                    verify(client, r.identity, raw, old, expect="reject")
            row = {"phase": case["name"], "history": case["history"], "ledger": r.identity, "role_map": case["role_map"],
                   "scene_digest": scene["scene_digest"] if scene else None, "valid_projection": scene is not None,
                   "raw_witness_identity_sha256": sha(raw_witness_identity(r)),
                   "stale_prior_receipts_refused": len(previous["receipts"]) if previous else 0, "queries": []}
            if scene is not None:
                row["actual_role_history"] = verify_matched_scene(scene, case)
            else:
                expect(not case["valid_projection"], "unexpected invalid actual scope")
            receipts = []
            for raw, answer in zip(HOLD, case["expected_answers"]):
                receipt = apply(client, r, raw, expected=answer, check_expected=True)
                if scene is not None:
                    proof_rows = verify_member_support(receipt, case, scene, prior)
                    expect(receipt["scene_digest"] == scene["scene_digest"], "actual scope receipt commits different evidence")
                else:
                    expect(receipt["answer"] is None and receipt["status"].startswith("abstain_unverified"),
                           "stale completeness certificate did not fail closed")
                    proof_rows = None
                receipts.append(receipt)
                row["queries"].append({"raw": raw, "answer": answer, "receipt_sha256": receipt["receipt_sha256"],
                                       "projection_status": receipt["status"], "member_proofs": proof_rows})
            # A new process and actual Store re-open before changing S's
            # evidence; verify all three exact physical receipts at this revision.
            client.close()
            client.open()
            for raw, receipt in zip(HOLD, receipts):
                again = client.call("a9z-apply", id=INQUIRY, ledger=r.identity, world=r.identity, raw=raw)
                expect(again == receipt, f"exact cold receipt changed: {case['name']} {raw}")
                verified = verify(client, r.identity, raw, receipt)
                expect(verified["receipt_sha256"] == receipt["receipt_sha256"], "cold verify hash mismatch")
            row["cold_exact_receipts"] = len(receipts)
            history[r.identity] = {"mutation_count": len(r.mutations), "raw_witness_identity": raw_witness_identity(r), "receipts": receipts}
            phase_rows.append(row)
            print("identity join", row["phase"], case["expected_answers"], "cold exact", row["cold_exact_receipts"], flush=True)
        expect(client.call("a9z-status", id=INQUIRY) == prior, "follow-up modified active prior acquisition/policy")
    finally:
        client.close()
    expect(graph_files(learned_db.parent) == expected_graph, "preserved main clean graph changed")
    expect(len(phase_rows) == 8 and sum(len(r["queries"]) for r in phase_rows) == 24 and sum(r["cold_exact_receipts"] for r in phase_rows) == 24,
           "identity-join physical query/cold denominator incomplete")
    summary = {"schema": "a9z-post-gate-identity-join-actual-v1", "separate_authored_regression": True,
               "actual_store": True, "simulator_only": True, "human_test": False,
               "main_frozen_denominator_changed": False, "main_active_policy_unchanged": True, "main_clean_graph_unchanged": True,
               "separate_design_sha256": file_sha(args.design_freeze), "main_gate": provenance,
               "evidence_phases": phase_rows, "physical_query_denominator": 24, "physical_query_expected": 24,
               "actual_A8_fresh_ledgers": 4, "cold_exact_receipts": 24,
               "stale_prior_receipts_refused": sum(r["stale_prior_receipts_refused"] for r in phase_rows),
               "main_followup_rpc_calls": client.count,
               "coverage_revocation_limitation": separate["design"]["coverage_revocation_limitation"]}
    persist(out / "SUMMARY.json", summary)
    print(json.dumps({k: v for k, v in summary.items() if k != "evidence_phases"}, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
