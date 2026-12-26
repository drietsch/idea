#!/usr/bin/env python3
"""Independent offline replay of future actual A9z logs.

Reads immutable RPC request/response receipts, not live Store and not the
actual driver's report as authority. Rebuilds A8 records, artifact/scope
commitments, source inventory, active selection and correction lineage,
every streamed finite row and all physical/cold receipts.
"""
import argparse
import copy
import json
from pathlib import Path
from teacher import NEW, HOLD, HOLD_N, canonical, sha, worlds, trajectories, teacher
from instrument import LedgerRecipe, project_independent, digest_bytes
from audit import (Attention, StreamAudit, binding_inventory, hypotheses, scope_objects,
                   audit_physical, raw_receipt_hash, replay_prior_source, verify_state_hashes)

INQUIRY = "a9z-actual-interval"


def rows(path):
    with path.open() as f:
        for i, line in enumerate(f):
            row = json.loads(line)
            assert i == row["sequence"]
            yield row["request"], row["response"]


def fresh_replica(identity):
    # No implicit source registration: reconstruct only exact logged mutations.
    r = LedgerRecipe.__new__(LedgerRecipe)
    r.identity = identity
    r.source = ""
    r.mutations, r.records, r.payloads = [], [], {}
    return r


def record_mutation(r, m):
    op = m["op"]
    if op == "source":
        r.records.append({"Source": m["source"]})
    elif op in ("observe", "correct"):
        a = m["artifact"]
        o = m["observation"] if op == "observe" else m["replacement"]
        assert a["digest"] == o["artifact_digest"] == digest_bytes(a["payload"].encode())
        r.payloads[a["digest"]] = a["payload"]
        r.records.append({"Observed": o})
        if op == "correct":
            r.records.append({"Supersession": {"old": m["old"], "replacement": len(r.records) - 1, "reason": m["reason"]}})
    else:
        raise AssertionError("unexpected actual mutation")
    r.mutations.append(m)


def independent_complete_signature(scene, binding, length):
    """Complete trace reconstructed from exact covered log; no point interpolation."""
    assert binding["endpoints"] == [0, length - 1]
    site = scene["manifest"]["places"].index(binding["place_id"])
    cls = scene["membership"][binding["class_id"]]
    result = []
    for obj in scene["manifest"]["objects"]:
        o = scene["objects"][obj]
        c = next(x for x in o["certificates"] if x["interval"] == binding["interval_id"])
        assert (c["start"], c["end"]) == (0, length - 1)
        state = c["start_site"]
        bits = (1 << length if cls[obj] else 0) | (1 if state == site else 0)
        witnessed = {w["time"]: w for w in o["witnesses"]}
        for t in range(1, length):
            if t in witnessed:
                w = witnessed[t]
                assert state == w["from"]
                state = w["to"]
            if state == site:
                bits |= 1 << t
        assert state == c["end_site"]
        result.append(bits)
    return tuple(sorted(result))


class History:
    def __init__(self, models, ops, inventory):
        self.base = Attention(models, ops, inventory)
        self.events = []
        self.inventory = inventory

    def current(self):
        inactive = {e["supersedes"] for e in self.events if e["supersedes"] is not None}
        grouped = {}
        conflict = False
        for e in self.events:
            if e["teacher"] in inactive:
                continue
            idx, label = e["index"], e["label"]
            if grouped.get(idx) is not None and label is not None and grouped[idx] != label:
                conflict = True
            if label is not None or idx not in grouped:
                grouped[idx] = label
        if conflict:
            return None
        alive = [h for h in self.inventory if all(y is None or self.base.vectors[canonical(h)][i] == y for i, y in grouped.items())]
        if not alive:
            return None
        groups = {self.base.vectors[canonical(h)] for h in alive}
        best = (0, None)
        for i in range(len(self.base.pool)):
            if i in grouped:
                continue
            yes = sum(g[i] for g in groups)
            score = min(yes, len(groups) - yes)
            if score > best[0]:
                best = (score, i)
        next_index = best[1] if len(grouped) < 64 and len(self.events) < 64 else None
        both = set(grouped.values()) >= {True, False}
        return {"alive": alive, "next": next_index, "behavior_classes": len(groups),
                "raw_candidates": len(self.inventory), "measured": len(grouped),
                "both_polarities": both, "eligible": both and len(groups) == 1 and next_index is None}

    def add(self, idx, req, challenge):
        before = self.current()
        identity = req["teacher"]["id"]
        assert identity not in {e["teacher"] for e in self.events}
        supersedes = req.get("supersedes")
        if not challenge:
            assert before is not None and before["next"] == idx and supersedes is None
        if supersedes is not None:
            old = next(e for e in self.events if e["teacher"] == supersedes)
            assert old["index"] == idx and supersedes not in {e["supersedes"] for e in self.events}
        self.events.append({"index": idx, "label": req["label"], "teacher": identity,
                            "supersedes": supersedes, "challenge": challenge})
        return self.current()

    def compare_state(self, result):
        verify_state_hashes(result)
        assert result["learning"] == self.current(), "independent exact current active hypothesis inventory differs"
        if result["learning"] is not None and result["learning"]["next"] is not None:
            assert tuple(result["next_world"]) == self.base.pool[result["learning"]["next"]]


def main_audit(out):
    frozen = json.loads((out / "FROZEN-ACTUAL.json").read_text())
    denominator = frozen["denominator"]
    control_design = frozen["controls"]
    controls = {(x["identity"], x["raw"]): x for x in control_design["static_controls"]}
    recipes, physical, point = {}, {}, {}
    clean_physical = {}
    clean_recipes = {}
    observed_controls = set()
    observed_stream_groups = []
    ops, models, pin, active, history = None, None, None, None, None
    status, inventory_report, prior_status, stream = None, None, None, None
    active_before_controls = None
    actual_A8_labels = 0
    preactivation_refusal = False
    rejected_requests = 0
    processed = 0
    for q, response in rows(out / "RPC-RECORDS.jsonl"):
        processed += 1
        op = q["op"]
        if not response["ok"]:
            rejected_requests += 1
            if op == "a9z-scene" and q["ledger"] in recipes:
                try:
                    project_independent(recipes[q["ledger"]])
                except (AssertionError, KeyError, ValueError):
                    pass
                else:
                    raise AssertionError("actual refusal but independent evidence projection admitted")
            continue
        result = response["result"]
        if op == "a9x-procedure-inventory":
            inventory_report = result
            ops = result["operators"]
        elif op == "a9z-source-pin":
            pin = result
            models = result["models"]
        elif op == "a9y-status":
            prior_status = result
            independent_old = replay_prior_source(pin, inventory_report, prior_status)
        elif op in ("a9x-event-apply", "a9y-apply"):
            key = canonical(q)
            if key in point:
                assert point[key] == result
            else:
                point[key] = result
        elif op in ("a9z-evidence-ingest", "evidence-apply"):
            ident = q["ledger"] if op == "a9z-evidence-ingest" else q["id"]
            replica = recipes.setdefault(ident, fresh_replica(ident))
            for mutation in q["mutations"] if op == "a9z-evidence-ingest" else [q["mutation"]]:
                record_mutation(replica, mutation)
            replica.compare_actual_view(result)
        elif op == "a9z-scene":
            assert project_independent(recipes[q["ledger"]]) == result
        elif op == "a9z-start":
            scene = project_independent(recipes[q["ledger"]])
            inv = binding_inventory(q["raw"], scene)
            assert result["root_binding_inventory"] == inv and result["binding"] == inv["bindings"][0]
            assert result["root_scene"]["projected"] == scene
            assert result["root_scope"] == scope_objects(scene, result["binding"])
            expected = hypotheses(models, result["binding"], ops)
            assert expected == result["hypotheses"] and pin == result["source_pin"] and models == result["source_models"]
            signature = independent_complete_signature(scene, result["binding"], 4)
            assert list(signature) == result["initial_signature"]
            history = History(models, ops, expected)
            history.compare_state(result)
            status = result
        elif op in ("a9z-status", "a9z-next", "a9z-observe", "a9z-challenge", "a9z-activate"):
            if result.get("status", "").startswith("abstain"):
                assert result["answer"] is None
                continue
            if op in ("a9z-observe", "a9z-challenge"):
                req = q["request"]
                scene = project_independent(recipes[req["ledger"]])
                e = result["events"][-1]
                assert scene == e["scene"]["projected"] and {**req, "supersedes": req.get("supersedes")} == e["request"]
                inv = binding_inventory(req["raw"], scene)
                assert inv == e["binding_inventory"] and inv["bindings"][0] == e["binding"]
                assert scope_objects(scene, e["binding"]) == e["scope"]
                signature = independent_complete_signature(scene, e["binding"], 4)
                idx = history.base.pool.index(signature)
                assert idx == e["index"] and list(signature) == e["world_signature"]
                payload = {"schema": "a9z-simulator-label-v1", "raw": req["raw"], "world": req["world"], "ledger": req["ledger"],
                           "label": req["label"], "scene_artifact_sha256": scene["scene_digest"]}
                assert json.loads(req["teacher"]["payload"]) == payload
                assert digest_bytes(req["teacher"]["payload"].encode()) == req["teacher"]["sha256"]
                if op == "a9z-observe":
                    assert teacher(NEW, trajectories(signature, 4), 0, 3) is req["label"]
                    actual_A8_labels += 1
                previous = history.current()
                expected_prior = {"learning": previous}
                if previous is None:
                    # This pilot's only contradiction control has opposite
                    # active same-index teacher labels until superseded.
                    expected_prior = {"refusal": "A9z conflicting active evidence labels"}
                assert sha(expected_prior) == e["prior_learning_sha256"]
                history.add(idx, req, op == "a9z-challenge")
            history.compare_state(result)
            status = result
            if op == "a9z-activate":
                assert result["activation"] is not None and result["learning"]["eligible"]
                assert result["activation"]["learning"] == history.current()
                active = result
                if active_before_controls is None:
                    active_before_controls = copy.deepcopy(result)
        elif op == "a9z-apply":
            assert raw_receipt_hash(result) == result["receipt_sha256"]
            key = (q["ledger"], q["raw"])
            if "scene" in result:
                scene = project_independent(recipes[q["ledger"]])
                assert result["source_pin_sha256"] == sha(pin)
                assert result["root_sha256"] == active["root_sha256"] and result["history_sha256"] == active["history_sha256"]
                assert result["activation_version"] == active["activation"]["version"]
                audit_physical(result, q["raw"], scene, models, active["learning"]["alive"], ops)
            else:
                assert result["answer"] is None
            if active is None:
                preactivation_refusal = True
                assert result["answer"] is None
            if key in controls and key not in observed_controls:
                expected = controls[key]
                assert result["answer"] is expected["answer"]
                observed_controls.add(key)
            physical[key] = result
        elif op == "a9z-verify":
            supplied = q["receipt"]
            assert supplied == physical[q["ledger"], q["raw"]]
            assert result["receipt_sha256"] == supplied["receipt_sha256"] and result["answer"] is supplied["answer"]
        elif op == "a9z-stream-open":
            assert stream is None or stream.offset < HOLD_N  # prior rejected/aborted control stream does not certify anything
            scene = project_independent(recipes[q["ledger"]])
            stream = StreamAudit(result, q["raw"], scene, models, active["learning"]["alive"], ops, denominator)
        elif op == "a9z-stream-batch":
            assert stream is not None
            stream.check_chunk(q["worlds"], result)
        elif op == "a9z-stream-close":
            assert stream is not None
            stats = stream.finish(result)
            stats.update(interval=stream.frame["endpoints"], raw=stream.raw)
            observed_stream_groups.append(stats)
            stream = None
            if len(observed_stream_groups) == 6:
                clean_physical = {k: v for k, v in physical.items() if k[0].startswith("a9z-actual-held-")}
                clean_recipes = copy.deepcopy(recipes)
        else:
            raise AssertionError(f"unaccounted successful RPC operation {op}")
    # Six complete groups, no successful incomplete stream.
    assert len(observed_stream_groups) == 6
    for g, expected in zip(observed_stream_groups, denominator["groups"]):
        assert (g["interval"], g["raw"]) == (expected["interval"], expected["raw"])
        assert g["denominator"] == expected["denominator"] and g["teacher_expected_digest"] == expected["authored_expected_answer_digest"]
        assert g["teacher_positive"] == expected["expected_positive"]
    assert len(clean_physical) == 24 and len({k[0] for k in clean_physical}) == 24
    assert len(observed_controls) == len(controls) and preactivation_refusal
    cold = {}
    for q, response in rows(out / "learned-cold/RPC-RECORDS.jsonl"):
        assert response["ok"]
        key = (q["ledger"], q["raw"])
        result = response["result"]
        if q["op"] == "a9z-apply":
            assert result == clean_physical[key]
            cold[key] = result
        elif q["op"] == "a9z-verify":
            assert q["receipt"] == cold[key] and result["receipt_sha256"] == cold[key]["receipt_sha256"]
        else:
            raise AssertionError("unexpected learned-cold operation")
    assert set(cold) == set(clean_physical)
    stale = {}
    for name in ("teaching-scene", "source-policy", "proof-generation"):
        data = list(rows(out / f"stale-{name}/RPC-RECORDS.jsonl"))
        q, response = data[-1]
        assert q["op"] == "a9z-apply" and (not response["ok"] or response["result"]["answer"] is None)
        if name == "teaching-scene":
            independent = copy.deepcopy(clean_recipes)
            changed = set()
            for request, reply in data:
                if request["op"] == "evidence-apply":
                    assert reply["ok"]
                    ident = request["id"]
                    record_mutation(independent[ident], request["mutation"])
                    independent[ident].compare_actual_view(reply["result"])
                    changed.add(ident)
                elif request["op"] == "a9z-scene":
                    ident = request["ledger"]
                    projected = project_independent(independent[ident])
                    assert projected == reply["result"]
                    assert projected["scene_digest"] != project_independent(clean_recipes[ident])["scene_digest"]
            assert changed and all(x.startswith("a9z-actual-teach-") for x in changed)
        elif name == "source-policy":
            revised = [reply["result"] for request, reply in data if request["op"] == "a9z-source-pin" and reply["ok"]]
            assert len(revised) == 1 and revised[0]["activation_record_sha256"] != pin["activation_record_sha256"]
            assert revised[0]["activation_version"] == pin["activation_version"] + 1
        else:
            inventories = [reply["result"] for request, reply in data if request["op"] == "a9x-procedure-inventory" and reply["ok"]]
            assert len(inventories) == 2 and inventories[0]["dependency_record_generation_sha256"] != inventories[1]["dependency_record_generation_sha256"]
            assert not ({x["evidence_id"] for x in inventories[0]["operators"]} & {x["evidence_id"] for x in inventories[1]["operators"]})
        stale[name] = len(data)
    expected_physical = {}
    for s in denominator["fixed_actual_samples"]:
        a, b = s["interval"]
        ident = f'a9z-actual-held-{a}-{b}-{s["frame"]}-{s["index"]}'
        expected_physical[ident, HOLD[s["frame"]]] = s["teacher_label"]
    assert set(expected_physical) == set(clean_physical)
    corrected = sum(clean_physical[k]["answer"] is expected_physical[k] for k in clean_physical)
    report = {
        "schema": "a9z-independent-post-audit-v1",
        "source_replay": independent_old, "actual_teacher_measurements": actual_A8_labels,
        "learned_raw_survivors": len(active_before_controls["learning"]["alive"]),
        "full_finite_groups": observed_stream_groups,
        "all_finite_rows": sum(x["denominator"] for x in observed_stream_groups),
        "finite_answered": sum(x["answered"] for x in observed_stream_groups),
        "finite_correct": sum(x["correct"] for x in observed_stream_groups),
        "finite_wrong_answered": sum(x["wrong_answered"] for x in observed_stream_groups),
        "actual_A8_observed": len(clean_physical), "actual_A8_correct": corrected,
        "cold_exact_receipts": len(cold), "static_controls_independently_replayed": len(observed_controls),
        "preactivation_refusal": preactivation_refusal, "stale_branch_calls": stale,
        "rejected_main_RPC": rejected_requests, "main_RPC": processed,
        "independent_human_test": False, "simulator_only": True, "new_corpus": False,
    }
    # Compare reported aggregates only after reconstructing the outputs.
    reported = json.loads((out / "SUMMARY.json").read_text())
    assert report["all_finite_rows"] == reported["finite_denominator"]
    assert report["finite_correct"] == reported["finite_correct"]
    assert report["finite_answered"] == reported["finite_answered"]
    assert report["finite_wrong_answered"] == reported["finite_wrong_answered"]
    assert report["actual_A8_correct"] == reported["actual_A8_heldout_correct"]
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    print(json.dumps(main_audit(args.out), indent=2, sort_keys=True))
