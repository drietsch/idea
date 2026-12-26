#!/usr/bin/env python3
"""Future actual Rust/Grafeo A9z driver. STAGED: do not run before canonical
integration, exact learned A9y graph restoration and explicit candidate freeze.

A separate true/false teacher observes complete simulator trajectories; the
learner receives only independently constructed bounded A8 records, scoped raw
utterance and teacher label. Every prior/learned pin, finite row, physical
receipt and correction branch is logged. Preserve clean learned graph before
adversarial controls. No general human-English competence claim.
"""
import argparse
import copy
import hashlib
from itertools import islice
import json
from pathlib import Path
import resource
import shutil
import subprocess

from teacher import NEW, HOLD, WINDOWS, TRAIN_WINDOW, TRAIN_N, HOLD_N, canonical, sha, worlds, trajectories, teacher
from instrument import (recipe, artifact, project_independent, compare_actual_scene, digest_bytes,
                        MANIFEST, SAMPLE, TRANSITION, ABSENT, COVERAGE, MEMBER)
from controls import control_recipes, point_only, path, witness_payload, coverage_payload, control_manifest
from audit import Attention, binding_inventory, hypotheses, scope_objects, audit_physical, raw_receipt_hash, StreamAudit, replay_prior_source
from freeze import build_manifest, graph_files, file_sha

INQUIRY = "a9z-actual-interval"
SOURCE = "a9y-actual-factor"
MAX_RPC = 4 * 1024 * 1024


def require(condition, why):
    if not condition:
        raise AssertionError(why)


def persist(path, value):
    with path.open("xb") as f:
        f.write(canonical(value))


def refused(result):
    return isinstance(result, dict) and (result.get("ok") is False
        or str(result.get("status", "")).startswith(("abstain", "refus", "unresolv", "stale", "conflict", "contradict"))
        or ("answer" in result and result["answer"] is None))


class Client:
    def __init__(self, binary, db, out):
        self.binary, self.db, self.out = binary, db, out
        self.out.mkdir(parents=True, exist_ok=True)
        self.p, self.stderr = None, None
        self.count = 0
        self.open()

    def open(self):
        require(self.p is None, "service already open")
        self.stderr = (self.out / "service-stderr.log").open("a")
        self.p = subprocess.Popen([str(self.binary), str(self.db), "a9z-serve"],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=self.stderr, text=True, bufsize=1)

    def close(self):
        if self.p is not None:
            self.p.stdin.close()
            try:
                code = self.p.wait(timeout=300)
            finally:
                self.p, self.stderr = None, self.stderr.close()
            require(code == 0, f"actual service exited {code}")

    def call(self, op, expect="ok", **kw):
        q = {"op": op, **kw}
        b = canonical(q)
        self.p.stdin.write(b.decode("utf-8") + "\n")
        self.p.stdin.flush()
        line = self.p.stdout.readline()
        require(bool(line), f"no actual RPC response {op}")
        out = json.loads(line)
        logged = q if len(b) <= MAX_RPC else {"op": op, "oversize_request_sha256": digest_bytes(b), "oversize_request_bytes": len(b)}
        with (self.out / "RPC-RECORDS.jsonl").open("ab") as log:
            log.write(canonical({"sequence": self.count, "request": logged, "response": out}) + b"\n")
        self.count += 1
        if expect == "ok":
            require(out.get("ok") is True, f"{op} error: {out.get('error')}")
        elif expect == "reject":
            require(out.get("ok") is False or refused(out.get("result")),
                    f"{op} did not refuse: {str(out)[:1200]}")
        else:
            raise ValueError(f"unknown expectation {expect}")
        return out["result"] if out.get("ok") else out


def measurement(raw, projected, label, ident, schema="a9z-simulator-label-v1", supersedes=None):
    info = {"schema": schema, "raw": raw, "ledger": projected["ledger"], "world": projected["manifest"]["world"],
            "label": label, "scene_artifact_sha256": projected["scene_digest"]}
    payload = canonical(info)
    req = {"raw": raw, "ledger": info["ledger"], "world": info["world"], "label": label,
           "teacher": {"id": ident, "payload": payload.decode(), "sha256": digest_bytes(payload)}}
    if supersedes is not None:
        req["supersedes"] = supersedes
    return req


def ingest(c, r, since=0, projected_valid=True):
    """Actual A8 request; compare exactly returned immutable ledger, then separate scope projection."""
    mutations = r.mutations[since:]
    require(0 < len(mutations) <= 128 and all(m["op"] in ("source", "observe") for m in mutations), "invalid instrument mutation batch")
    v = c.call("a9z-evidence-ingest", ledger=r.identity, mutations=mutations)
    r.compare_actual_view(v)
    actual = c.call("a9z-scene", expect="ok" if projected_valid else "reject", ledger=r.identity, world=r.identity)
    if projected_valid:
        return compare_actual_scene(r, actual)
    try:
        project_independent(r)
    except (AssertionError, KeyError, ValueError):
        return None
    raise AssertionError("independent interpreter admitted expected-invalid scene")


def correct(c, r, old, payload, reason):
    new = r.correct(old, payload, reason)
    actual = c.call("evidence-apply", id=r.identity, mutation=r.mutations[-1])
    r.compare_actual_view(actual)
    return new


def apply(c, r, raw, expected=None, check_expected=False):
    result = c.call("a9z-apply", id=INQUIRY, ledger=r.identity, world=r.identity, raw=raw)
    require(raw_receipt_hash(result) == result["receipt_sha256"], "physical receipt digest differs")
    answer = result["answer"]
    require(answer is None or type(answer) is bool, "malformed tri-state result")
    if check_expected:
        require(answer is expected, f"control {r.identity}: got {answer}, expected {expected}")
    return result


def verify(c, ident, raw, receipt, expect="ok"):
    return c.call("a9z-verify", expect=expect, id=INQUIRY, ledger=ident, world=ident, raw=raw, receipt=receipt)


def old_point_receipts(c):
    """Old A9x and composed A9y meanings must not be reinterpreted as intervals."""
    a9x = c.call("a9x-event-apply", id="a9x-actual-frame-0", ledger="a9x-actual-init-0", world="a9x-actual-init-0",
                raw="Did each moss token return to the yard?")
    a9y = c.call("a9y-apply", id=SOURCE, ledger="a9y-actual-held-0-0", world="a9y-actual-held-0-0",
                raw="Did each silver tile enter the north bay?")
    require(type(a9x["answer"]) is bool and type(a9y["answer"]) is bool, "earlier point policy unavailable")
    return {"a9x": a9x, "a9y": a9y}


def audit_prior(c, pin, operator_inventory):
    require(pin["id"] == SOURCE and pin["operators"] == operator_inventory["operators"] and
            pin["operator_inventory_sha256"] == operator_inventory["inventory_sha256"], "current source/operator inventory mismatch")
    models = pin["models"]
    require(models and models == [x["model"] for x in pin["alive"]], "raw source-model identities changed")
    require(pin["source_pin_sha256"] == sha(pin["source_pins"]), "old A9x source pin commitment differs")
    require(len(pin["source_pins"]) == 3 and pin["history"] and pin["activation_record_sha256"], "incomplete A9y source proof")
    # Earlier source root and active samples are actual point evidence, not
    # used to infer any transition. Read every prior A9y measurement and
    # independently rederive its original no-return teacher label.
    root = c.call("a9x-scene", ledger="a9y-actual-init", world="a9y-actual-init")
    require(root["scene_digest"] == pin["root_scene_digest"], "old A9y root scene pin differs")
    for h in pin["history"]:
        s = c.call("a9x-scene", ledger=h["ledger"], world=h["world"])
        require(s["scene_digest"] == h["scene_digest"], "old A9y active teacher scene digest differs")
        m = s["manifest"]
        restrictor = s["classes"][m["classes"][0]]
        place = s["occupancy"][m["places"][0]]
        bits = sorted((8 if o in restrictor else 0) | sum((1 << t) for t in range(3) if o in place[t]) for o in m["objects"])
        require(bits == h["world_signature"], "old A9y exact point signature differs")
        r = [x for x in bits if x & 8]
        y = not any(bool(x & 1) and not bool(x & 2) and bool(x & 4) for x in r)
        require(y == h["label"], "prior A9y independent point teacher differs")
        req = measurement(h["raw"], s, y, h["teacher_id"], schema="a9y-simulator-label-v1")
        require(req["teacher"]["sha256"] == h["teacher_sha256"], "prior teacher artifact binding differs")
    return models


def acquired_status(state, r, raw, expected_signature, hypotheses_raw, models, operators, attention):
    expected = project_independent(r)
    require(state["source_models"] == models and state["operators"] == operators and state["hypotheses"] == hypotheses_raw,
            "actual learned model/owner inventory changed during acquisition")
    attention.verify(state)
    if state["event_count"]:
        e = state["events"][-1]
        require(e["scene"]["projected"] == expected and e["world_signature"] == list(expected_signature),
                "measured scene or exact typed signature differs")
        inv = binding_inventory(raw, expected)
        require(inv == e["binding_inventory"] and inv["bindings"][0] == e["binding"], "measurement raw alias binding differs")
        require(scope_objects(expected, e["binding"]) == e["scope"], "measurement witness/coverage scope differs")


def preserve(c, dest, out, observations):
    c.close()
    require(not dest.exists(), "learned destination already exists")
    before = graph_files(c.db.parent)
    shutil.copytree(c.db.parent, dest, ignore=shutil.ignore_patterns("*.idea.lock"))
    require(graph_files(dest) == before, "learned graph exact physical restoration failed")
    db = dest / c.db.name
    native = subprocess.run([str(c.binary), str(db), "snapshot-audit"], check=True, capture_output=True, timeout=300)
    logical = json.loads(native.stdout)
    persist(out / "LEARNED-SNAPSHOT-AUDIT.json", logical)
    cold = Client(c.binary, db, out / "learned-cold")
    try:
        for ident, raw, receipt in observations:
            actual = cold.call("a9z-apply", id=INQUIRY, ledger=ident, world=ident, raw=raw)
            require(actual == receipt, f"cold learned receipt differs {ident}")
            verify(cold, ident, raw, receipt)
    finally:
        cold.close()
    require(graph_files(dest) == before, "cold check changed learned graph bytes or file modes")
    persist(out / "LEARNED-GRAPH-MANIFEST.json", before)
    return {"logical_sha256": logical["logical_sha256"], "records": logical["records"],
            "nonlock_files": len(before), "physical_manifest_sha256": sha(before),
            "cold_receipts_exact": len(observations), "cold_rpc_calls": cold.count}


def stream_group(c, active, models, ops, denominator, group, samples, batch_size):
    window, f = tuple(group["interval"]), group["frame"]
    raw = HOLD[f]
    actual_rows = []
    observed = {}
    anchor = None
    for sample in samples:
        idx, signature = int(sample["index"]), tuple(sample["world"])
        ident = f"a9z-actual-held-{window[0]}-{window[1]}-{f}-{idx}"
        people = trajectories(signature, 5)
        r = recipe(people, ident, window, unseen=True)
        scene = ingest(c, r)
        expected = teacher(raw, people, *window)
        require(expected is sample["teacher_label"], "fixed teacher label differs")
        receipt = apply(c, r, raw)
        audit_physical(receipt, raw, scene, models, active["learning"]["alive"], ops)
        verify(c, ident, raw, receipt)
        actual_rows.append({"identity": ident, "index": idx, "teacher_label": expected, "answer": receipt["answer"],
                            "scene_digest": scene["scene_digest"], "receipt_sha256": receipt["receipt_sha256"]})
        observed[idx] = (ident, raw, receipt)
        if anchor is None:
            anchor = (ident, scene)
    require(len(actual_rows) == 4 and sum(x["teacher_label"] for x in actual_rows) == 2, "fixed physical denominator polarity")
    ident, scene = anchor
    manifest = c.call("a9z-stream-open", id=INQUIRY, ledger=ident, world=ident, raw=raw)
    require(manifest["source_pin"] == active["source_pin"] and manifest["root_sha256"] == active["root_sha256"] and
            manifest["history_sha256"] == active["history_sha256"], "reader pin differs from acquired activation")
    audit = StreamAudit(manifest, raw, scene, models, active["learning"]["alive"], ops, denominator)
    pool = iter(worlds(5, (4,)))
    while (block := list(islice(pool, batch_size))):
        offset = audit.offset
        result = c.call("a9z-stream-batch", stream_id=manifest["stream_id"], offset=offset, worlds=block)
        audit.check_chunk(block, result)
        for k, (iden, rr, receipt) in observed.items():
            if offset <= k < audit.offset:
                require(result["answers"][k - offset] is receipt["answer"], "physical and typed same signature differ")
    close = c.call("a9z-stream-close", stream_id=manifest["stream_id"])
    evaluated = audit.finish(close)
    require(evaluated["teacher_expected_digest"] == group["authored_expected_answer_digest"] and
            evaluated["teacher_positive"] == group["expected_positive"], "fixed teacher denominator changed")
    evaluated.update({"raw": raw, "interval": window, "frame": f, "actual_A8_observed": actual_rows,
                      "actual_A8_correct": sum(row["answer"] is row["teacher_label"] for row in actual_rows)})
    return evaluated, list(observed.values())


def static_controls(c, models, alive, ops):
    completed, fixtures = [], {}
    for name, r, raw, valid, answer in control_recipes():
        if r.identity not in fixtures:
            scene = ingest(c, r, projected_valid=valid)
            fixtures[r.identity] = r, scene
        else:
            old, scene = fixtures[r.identity]
            require(old.mutations == r.mutations, "reused physical control recipe differs")
        receipt = apply(c, r, raw, expected=answer, check_expected=True)
        if valid:
            audit_physical(receipt, raw, scene, models, alive, ops)
        else:
            require(receipt["status"].startswith("abstain"), "invalid projection returned authority")
        verify(c, r.identity, raw, receipt)
        completed.append(name)
    return completed, fixtures


def dynamic_evidence_controls(c, fixtures, models, alive, ops):
    done = []
    # Two matched point-only observations are underdetermined on the same
    # raw interval question. Append actual independently witnessed changes or
    # an explicit negative certificate to the SAME ledgers and verify revision.
    stay, ss = fixtures["a9z-control-point_stay_unknown"]
    excursion, es = fixtures["a9z-control-point_excursion_unknown"]
    prior_s, prior_e = apply(c, stay, NEW), apply(c, excursion, NEW)
    require(prior_s["answer"] is None and prior_e["answer"] is None, "point-only claim was not withheld")
    obj = excursion.manifest["objects"][0]
    since = len(excursion.mutations)
    leave = excursion.append(witness_payload(excursion, obj, 12, True, False))
    back = excursion.append(witness_payload(excursion, obj, 17, False, True))
    es = ingest(c, excursion, since=since)
    current = apply(c, excursion, NEW, expected=True, check_expected=True)
    audit_physical(current, NEW, es, models, alive, ops)
    verify(c, excursion.identity, NEW, prior_e, expect="reject")
    obj_s = stay.manifest["objects"][0]
    since = len(stay.mutations)
    stay_cov = stay.append(coverage_payload(stay, obj_s, 10, 20, True, True, []))
    ss = ingest(c, stay, since=since)
    current_s = apply(c, stay, NEW, expected=False, check_expected=True)
    audit_physical(current_s, NEW, ss, models, alive, ops)
    verify(c, stay.identity, NEW, prior_s, expect="reject")
    done.append("identical_samples_then_witness_or_coverage_revision")
    # Positive witness revoked by explicit same-source same-event revision to
    # negative exact transition. The remaining partial evidence is unknown.
    p = excursion.payload(leave)
    p["schema"] = ABSENT
    correct(c, excursion, leave, p, "authored instrument revokes previous directed transition witness")
    es = c.call("a9z-scene", ledger=excursion.identity, world=excursion.identity)
    compare_actual_scene(excursion, es)
    revoked = apply(c, excursion, NEW, expected=None, check_expected=True)
    audit_physical(revoked, NEW, es, models, alive, ops)
    verify(c, excursion.identity, NEW, current, expect="reject")
    done.append("positive_witness_revoked_no_false_without_coverage")
    # Same-label endpoint replacement invalidates the old completeness
    # certificate; explicitly remeasure its endpoint record reference.
    old = stay.samples[obj_s, 10, stay.inside]
    new = correct(c, stay, old, stay.payload(old), "authored same-label endpoint remeasurement")
    c.call("a9z-scene", expect="reject", ledger=stay.identity, world=stay.identity)
    apply(c, stay, NEW, expected=None, check_expected=True)
    verify(c, stay.identity, NEW, current_s, expect="reject")
    cert = stay.payload(stay_cov)
    cert["start_sample_record"] = new
    correct(c, stay, stay_cov, cert, "authored exact complete-log certificate remeasurement")
    now_scene = c.call("a9z-scene", ledger=stay.identity, world=stay.identity)
    compare_actual_scene(stay, now_scene)
    revised = apply(c, stay, NEW, expected=False, check_expected=True)
    audit_physical(revised, NEW, now_scene, models, alive, ops)
    require(revised != current_s, "same-label revision did not version physical receipt")
    verify(c, stay.identity, NEW, current_s, expect="reject")
    done.append("same_label_endpoint_revision_invalidates_and_rechecks_coverage")
    # A true hash tamper fails at A8 and must not mutate record history.
    r = point_only(path(21), "a9z-control-artifact-hash")
    ingest(c, r)
    before = c.call("evidence-view", id=r.identity)
    p = {"schema": SAMPLE, "world": r.identity, "object": r.manifest["objects"][0],
         "site": r.inside, "time": 5, "present": True}
    o, a = artifact(p, r.source)
    a["payload"] += " "
    c.call("evidence-apply", expect="reject", id=r.identity, mutation={"op": "observe", "observation": o, "artifact": a})
    require(c.call("evidence-view", id=r.identity) == before, "bad artifact hash changed actual ledger")
    done.append("artifact_hash_tamper_atomic")
    # A syntactically valid A8 observation with artifact correctly hashed but
    # typed event different from payload must not acquire scope authority.
    o, a = artifact(p, r.source)
    o["event"]["time"] = "tick-06"
    c.call("evidence-apply", id=r.identity, mutation={"op": "observe", "observation": o, "artifact": a})
    c.call("a9z-scene", expect="reject", ledger=r.identity, world=r.identity)
    apply(c, r, NEW, expected=None, check_expected=True)
    done.append("typed_payload_event_mismatch")
    # Proof receipt tamper, valid prior observed scene retained.
    r, scene = fixtures["a9z-control-complete-excursion"]
    receipt = apply(c, r, NEW)
    bad = copy.deepcopy(receipt)
    bad["answer"] = not receipt["answer"]
    verify(c, r.identity, NEW, bad, expect="reject")
    done.append("physical_query_receipt_tamper")
    return done


def teacher_revision_controls(c, first, anchor, models, alive, operators):
    ident, raw, prior = anchor
    first_r, first_scene, first_request = first
    label = first_request["label"]
    old = c.call("a9z-apply", id=INQUIRY, ledger=ident, world=ident, raw=raw)
    bad = measurement(NEW, first_scene, label, "a9z-bad-teacher")
    bad["teacher"]["payload"] += " "
    c.call("a9z-challenge", expect="reject", id=INQUIRY, request=bad)
    require(c.call("a9z-apply", id=INQUIRY, ledger=ident, world=ident, raw=raw) == old, "bad teacher changed activation")
    conflict = measurement(NEW, first_scene, not label, "a9z-conflicting-teacher")
    status = c.call("a9z-challenge", id=INQUIRY, request=conflict)
    require(status["status"] == "contradictory_or_no_surviving_program", "teacher conflict retained authority")
    c.call("a9z-apply", expect="reject", id=INQUIRY, ledger=ident, world=ident, raw=raw)
    correction = measurement(NEW, first_scene, label, "a9z-explicit-teacher-correction",
                             supersedes=conflict["teacher"]["id"])
    revised = c.call("a9z-challenge", id=INQUIRY, request=correction)
    require(revised["status"] == "eligible_for_activation" and revised["activation"] is None, "old active policy survived teacher revision")
    current = c.call("a9z-activate", id=INQUIRY)
    require(current["status"] == "active_conditional_behavior", "corrected policy failed to reactivate")
    now = c.call("a9z-apply", id=INQUIRY, ledger=ident, world=ident, raw=raw)
    require(now["answer"] is old["answer"] and now["activation_version"] == old["activation_version"] + 1 and now != old,
            "teacher correction did not version same truth")
    verify(c, ident, raw, old, expect="reject")
    return ["teacher_payload_tamper", "conflicting_teacher_withheld", "explicit_teacher_supersession_and_reactivation"]


def stream_controls(c, anchor):
    ident, raw, _ = anchor
    m = c.call("a9z-stream-open", id=INQUIRY, ledger=ident, world=ident, raw=raw)
    sid = m["stream_id"]
    pool = iter(worlds(5, (4,)))
    one, two = next(pool), next(pool)
    for req in (
        {"stream_id": "0" * 64, "offset": 0, "worlds": [one]},
        {"stream_id": sid, "offset": 1, "worlds": [two]},
        {"stream_id": sid, "offset": 0, "worlds": [two]},
        {"stream_id": sid, "offset": 0, "worlds": [one] * 4097},
    ):
        c.call("a9z-stream-batch", expect="reject", **req)
    c.call("a9z-stream-close", expect="reject", stream_id=sid)
    c.call("evidence-apply", expect="reject", id=ident, mutation={"op": "source", "source": {
        "id": "a9z-stream-control-forbidden-source", "world": ident, "attestation": "must not mutate while pinned"}})
    first = c.call("a9z-stream-batch", stream_id=sid, offset=0, worlds=[one])
    require(first["offset"] == 0 and first["next_offset"] == 1, "rejected requests advanced locked stream")
    c.call("a9z-stream-batch", expect="reject", stream_id=sid, offset=0, worlds=[one])
    c.call("a9z-stream-close", expect="reject", stream_id=sid)
    # EOF abort must not return a successful complete denominator.
    c.close()
    c.open()
    require(c.call("a9z-apply", id=INQUIRY, ledger=ident, world=ident, raw=raw)["answer"] is not None,
            "stream abort changed active policy")
    return ["stream_identity_offset_order_and_size", "incomplete_close_no_authority", "read_only_mutation_refused", "stream_duplicate_slice_refused"]


def stale_controls(binary, learned, out, first, anchor, source_pin):
    """Independent disposable branches, not mutation of the preserved learned graph."""
    reports = {}
    base = graph_files(learned)
    for name in ("teaching-scene", "source-policy", "proof-generation"):
        branch = out / ("stale-" + name)
        branch.mkdir()
        clone = branch / "graph"
        shutil.copytree(learned, clone, ignore=shutil.ignore_patterns("*.idea.lock"))
        require(graph_files(clone) == base, "stale branch initial graph differs")
        c = Client(binary, clone / "idea.grafeo", branch)
        try:
            if name == "teaching-scene":
                r = copy.deepcopy(first[0])
                obj = r.manifest["objects"][0]
                a = r.manifest["intervals"][0]["start"]
                old_cov = r.coverage[obj]
                p = r.payload(old_cov)
                old = p["start_sample_record"]
                new = correct(c, r, old, r.payload(old), "authored same-label teaching point remeasurement")
                p["start_sample_record"] = new
                correct(c, r, old_cov, p, "authored complete teaching certificate remeasurement")
                scene = c.call("a9z-scene", ledger=r.identity, world=r.identity)
                compare_actual_scene(r, scene)
                require(scene["scene_digest"] != first[1]["scene_digest"], "teaching scope did not actually revise")
            elif name == "source-policy":
                h = source_pin["history"][0]
                s = c.call("a9x-scene", ledger=h["ledger"], world=h["world"])
                req = measurement(h["raw"], s, h["label"], "a9z-stale-source-same-label",
                                  schema="a9y-simulator-label-v1", supersedes=h["teacher_id"])
                c.call("a9y-challenge", id=SOURCE, request=req)
                c.call("a9y-activate", id=SOURCE)
                pin = c.call("a9z-source-pin", id=SOURCE)
                require(pin["activation_record_sha256"] != source_pin["activation_record_sha256"], "source policy did not really revise")
            else:
                before = c.call("a9x-procedure-inventory")
                source = next((o for o in before["operators"] if o["id"] == "a9j:a9x-inq-q1"), None)
                require(source is not None and source["table"][0] is False, "previous exact proof dependency unavailable")
                c.call("procedural-challenge", id="a9x-inq-q1", feedback={"world": {"universe": ["k0"], "restrictor": ["k0"],
                      "scope": [], "complete_membership": True}, "truth": False,
                      "source": {"kind": "caller_attested", "measurement_id": "a9z-stale-proof-contradiction-free", "complete_world_attested": True},
                      "supersedes": None})
                after = c.call("a9x-procedure-inventory")
                require(after["dependency_record_generation_sha256"] != before["dependency_record_generation_sha256"],
                        "proof generation unchanged")
            ident, raw, _ = anchor
            c.call("a9z-apply", expect="reject", id=INQUIRY, ledger=ident, world=ident, raw=raw)
            reports[name] = {"refused": True, "rpc_calls": c.count}
        finally:
            c.close()
        require(graph_files(learned) == base, "stale dependency branch modified learned graph")
    return reports


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("db", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--prior-graph-manifest", type=Path, required=True)
    parser.add_argument("--prior-snapshot-audit", type=Path, required=True)
    parser.add_argument("--freeze", type=Path, required=True)
    parser.add_argument("--learned-copy", type=Path, required=True)
    parser.add_argument("--batch-size", type=int, default=4096)
    parser.add_argument("--execute-frozen", action="store_true", help="explicit next-run actual canonical execution")
    a = parser.parse_args()
    require(a.execute_frozen, "stage only: explicit actual execution flag missing")
    binary, db, out, dest = (x.resolve() for x in (a.binary, a.db, a.out, a.learned_copy))
    require(1 <= a.batch_size <= 4096 and not out.exists() and not dest.exists(), "invalid batch/output")
    require(db.parent != dest and db.parent not in dest.parents and db.parent not in out.parents and db.parent != out,
            "actual graph family must be independent")
    frozen = json.loads(a.freeze.read_text())
    actual_freeze = build_manifest(binary, db, a.prior_graph_manifest, a.prior_snapshot_audit)
    require(canonical(frozen) == canonical(actual_freeze), "candidate, prior graph or frozen test design changed")
    out.mkdir(parents=True)
    persist(out / "FROZEN-ACTUAL.json", frozen)
    persist(out / "FROZEN-DENOMINATOR.json", frozen["denominator"])
    persist(out / "FROZEN-CONTROLS.json", frozen["controls"])
    native = subprocess.run([str(binary), str(db), "snapshot-audit"], check=True, capture_output=True, timeout=300)
    prior = json.loads(native.stdout)
    require(prior["logical_sha256"] == frozen["prior_graph_logical_sha256"] and prior["records"] == frozen["prior_graph_records"],
            "actual prior logical snapshot differs")
    require(graph_files(db.parent) == frozen["graph_physical"], "prior cold logical audit altered files")
    report = {"schema": "a9z-actual-store-interval-gate-v1", "simulator_only": True, "new_corpus": False,
              "independent_human_test": False, "actual_candidate_sha256": file_sha(a.freeze), "groups": [],
              "heldout_whole_frame_teaching": 0, "point_history_reinterpreted_as_interval": False}
    c = Client(binary, db, out)
    try:
        operator_inventory = c.call("a9x-procedure-inventory")
        ops = operator_inventory["operators"]
        require(operator_inventory["complete_inventory_replayed"] and operator_inventory["independent_program_proofs_replayed_this_request"],
                "proof-linked operator inventory not cold replayed")
        require(len(ops) >= 7 and len(ops) == len({x["id"] for x in ops}), "missing full actual seven-or-more raw operators")
        pin = c.call("a9z-source-pin", id=SOURCE)
        models = audit_prior(c, pin, operator_inventory)
        old_status = c.call("a9y-status", id=SOURCE)
        source_replay = replay_prior_source(pin, operator_inventory, old_status)
        previous = old_point_receipts(c)
        persist(out / "SOURCE-PIN-FREEZE.json", {"prior_a9y": pin, "prior_a9y_status": old_status, "operators": operator_inventory,
                                                "independent_source_replay": source_replay, "point_regression": previous})
        train_pool = tuple(worlds(4, (1, 2, 3)))
        witness = tuple(frozen["denominator"]["initial_grounding_signature"])
        require(witness in train_pool, "preregistered root grounding outside training domain")
        r = recipe(trajectories(witness, 4), "a9z-actual-init", TRAIN_WINDOW)
        initial_scene = ingest(c, r)
        state = c.call("a9z-start", id=INQUIRY, source_id=SOURCE, raw=NEW, ledger=r.identity, world=r.identity)
        inv = binding_inventory(NEW, initial_scene)
        require(inv == state["root_binding_inventory"] and inv["bindings"][0] == state["binding"], "initial raw alias cover differs")
        require(scope_objects(initial_scene, state["binding"]) == state["root_scope"] and state["root_scene"]["projected"] == initial_scene,
                "initial independently projected scope/root evidence differs")
        inventory = hypotheses(models, state["binding"], ops)
        require(inventory == state["hypotheses"] and state["source_pin"] == pin and state["source_models"] == models,
                "full independent source-model/interval-program alternative product differs")
        persist(out / "ALL-RAW-HYPOTHESES-FREEZE.json", state)
        attention = Attention(models, ops, inventory)
        attention.verify(state)
        # Genuine competing executable hypotheses before acquisition:
        # complete fixed counterexample on a separate physical observation.
        # This is preactivation authority refusal, NOT an activated model-
        # disagreement status. With all six behaviors distinguished by the
        # complete training pool, an active disagreement is not guaranteed.
        # Initial root grounding is the preregistered (21,) complete trace;
        # no additional control observation is added to the learned graph.
        from audit import predict_signature
        tables = {o["id"]: o["table"] for o in ops}
        possibilities = {predict_signature(tables[h["training_operator_id"]], h["program"]["steps"], witness, 4, *TRAIN_WINDOW)
                         for h in inventory}
        require(possibilities == {True, False}, "fixed unresolved interval AST disagreement not present")
        c.call("a9z-apply", expect="reject", id=INQUIRY, ledger=r.identity, world=r.identity, raw=NEW)
        report["preactivation_disagreement"] = {"fixed_signature": witness, "both_polarities": True,
                                               "authority_withheld": True, "not_postactivation_claim": True}
        measured = []
        while (idx := attention.next()) is not None:
            require(len(measured) < 64 and state["learning"]["next"] == idx, "active measurement bound/selection differs")
            signature = train_pool[idx]
            people = trajectories(signature, 4)
            r = recipe(people, f"a9z-actual-teach-{idx}", TRAIN_WINDOW)
            scene = ingest(c, r)
            label = teacher(NEW, people, *TRAIN_WINDOW)
            require(type(label) is bool, "complete independent simulator teacher unresolved")
            request = measurement(NEW, scene, label, r.identity + "-teacher")
            state = c.call("a9z-observe", id=INQUIRY, request=request)
            attention.observe(idx, label)
            acquired_status(state, r, NEW, signature, inventory, models, ops, attention)
            measured.append((r, scene, request))
            print("A9z selected", idx, label, "remaining raw", len(attention.alive), flush=True)
        require({m[2]["label"] for m in measured} == {True, False} and state["status"] == "eligible_for_activation",
                "actual evidence did not resolve eligible interval behavior")
        active = c.call("a9z-activate", id=INQUIRY)
        require(active["status"] == "active_conditional_behavior", "actual interval activation failed")
        attention.verify(active)
        persist(out / "ACQUISITION-FREEZE.json", {"active": active, "attention": attention.rows})
        report.update({"source_operators": len(ops), "source_models": len(models), "raw_hypotheses": len(inventory),
                       "raw_survivors": len(attention.alive), "actual_A8_teaching_labels": len(measured),
                       "activation_freeze_sha256": file_sha(out / "ACQUISITION-FREEZE.json")})
        observations = []
        denominator = frozen["denominator"]
        for group in denominator["groups"]:
            samples = [x for x in denominator["fixed_actual_samples"] if x["frame"] == group["frame"] and x["interval"] == group["interval"]]
            stats, rows = stream_group(c, active, models, ops, denominator, group, samples, a.batch_size)
            observations.extend(rows)
            report["groups"].append(stats)
            print("A9z finite group", group["interval"], group["frame"], stats["correct"], "/", stats["denominator"],
                  "actual A8", stats["actual_A8_correct"], "/ 4", flush=True)
        require(len(observations) == 24 and len({x[0] for x in observations}) == 24, "actual heldout observation denominator")
        require(old_point_receipts(c) == previous, "A9z altered exact previous point/composed-point receipts")
        report["old_point_and_composed_point_receipts_exact"] = True
        report["learned_private_copy"] = preserve(c, dest, out, observations)
        # No adversarial branch is included in the clean learned graph.
        c.open()
        controls_done, fixtures = static_controls(c, models, active["learning"]["alive"], ops)
        controls_done += dynamic_evidence_controls(c, fixtures, models, active["learning"]["alive"], ops)
        controls_done += stream_controls(c, observations[0])
        controls_done += teacher_revision_controls(c, measured[0], observations[0], models, active["learning"]["alive"], ops)
        c.close()
        report["stale_dependencies"] = stale_controls(binary, dest, out, measured[0], observations[0], pin)
        report["actual_controls"] = controls_done
        report["actual_control_count"] = len(controls_done) + len(report["stale_dependencies"]) + 2
        report["finite_denominator"] = sum(x["denominator"] for x in report["groups"])
        report["finite_answered"] = sum(x["answered"] for x in report["groups"])
        report["finite_correct"] = sum(x["correct"] for x in report["groups"])
        report["finite_wrong_answered"] = sum(x["wrong_answered"] for x in report["groups"])
        report["actual_A8_heldout_count"] = len(observations)
        report["actual_A8_heldout_correct"] = sum(x["actual_A8_correct"] for x in report["groups"])
        report["main_rpc_calls"] = c.count
        report["peak_child_rss_kib"] = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        report["finite_gate_pass"] = report["finite_correct"] == report["finite_denominator"] == 4284720 and report["finite_wrong_answered"] == 0
        report["actual_physical_gate_pass"] = report["actual_A8_heldout_correct"] == len(observations) == 24
        report["genuine_postactivation_model_disagreement"] = "not established by the fixed actual pilot; six programs distinguished before activation"
        persist(out / "SUMMARY.json", report)
        print(json.dumps(report, indent=2, sort_keys=True), flush=True)
    finally:
        c.close()


if __name__ == "__main__":
    main()
