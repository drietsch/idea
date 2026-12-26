#!/usr/bin/env python3
"""Prospectively fixed actual Rust/Grafeo A9y evaluation.

Consumes an exact pre-run freeze of the candidate and recovered learned A9x
Store, uses the independent authored three-tick scene teacher, logs every
request + response, evaluates all five untaught raw recombinations and all 20
fixed observed scenes, and preserves a pre-adversarial complete learned copy.
No human or external-world accuracy claim.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess

from freeze import build_manifest, file_sha, graph_files
from teacher import (
    BASE, EXT, HOLD, SOURCE_IDS, TRAIN, TEST, FIXED_INDICES, canonical, digest,
    scene, teacher, label_signature, AMB_SOURCE, AMB_EXT, AMB_QUERY, AMB_WITNESS,
    AMB_SOURCE_ID, AMB_INQUIRY,
)

INQUIRY = "a9y-actual-factor"
MAX_REQUEST_BYTES = 4 * 1024 * 1024


def need(check, message):
    if not check:
        raise AssertionError(message)


def sha_bytes(value):
    return hashlib.sha256(value).hexdigest()


def persist(path, value):
    with path.open("xb") as f:
        f.write(canonical(value))


def refused(result):
    return isinstance(result, dict) and (
        result.get("ok") is False
        or str(result.get("status", "")).startswith(("abstain", "refus", "unresolv", "stale", "conflict", "contradict"))
        or ("answer" in result and result["answer"] is None)
    )


class Client:
    def __init__(self, binary, db, out, command="a9y-serve"):
        self.binary, self.db, self.out, self.command = binary, db, out, command
        self.rows = []
        self.p = None
        self.error_log = None
        out.mkdir(parents=True, exist_ok=True)
        self.open()

    def open(self):
        need(self.p is None, "service already open")
        self.error_log = (self.out / "service-stderr.log").open("a")
        self.p = subprocess.Popen(
            [str(self.binary), str(self.db), self.command],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.error_log,
            text=True, bufsize=1,
        )

    def close(self):
        if self.p is not None:
            self.p.stdin.close()
            try:
                code = self.p.wait(timeout=300)
            finally:
                self.p = None
                self.error_log.close()
                self.error_log = None
            need(code == 0, f"service exited {code}")

    def call(self, op, expect="ok", **kw):
        q = {"op": op, **kw}
        b = canonical(q)
        self.p.stdin.write(b.decode("utf-8") + "\n")
        self.p.stdin.flush()
        line = self.p.stdout.readline()
        need(line, f"no response {op}")
        out = json.loads(line)
        logged = q if len(b) <= MAX_REQUEST_BYTES else {
            "op": op, "oversize_request_sha256": sha_bytes(b), "oversize_request_bytes": len(b)
        }
        row = {"sequence": len(self.rows), "request": logged, "response": out}
        with (self.out / "RPC-RECORDS.jsonl").open("ab") as log:
            log.write(canonical(row) + b"\n")
        self.rows.append({"op": op, "ok": out.get("ok", False)})
        if expect == "ok":
            need(out.get("ok") is True, f"{op} failed: {out.get('error')}")
        elif expect == "reject":
            need(out.get("ok") is False or refused(out.get("result")),
                 f"{op} did not refuse: {out.get('result', '')!s}"[:1200])
        else:
            raise ValueError(f"unknown expectation {expect}")
        return out["result"] if out.get("ok") else out


def ingest(c, bits, identity, unseen=False, alter=None, expect="ok"):
    sc = scene(bits, identity, unseen)
    if alter:
        alter(sc)
    s = c.call("a9x-scene-ingest", expect=expect, ledger=identity, request=sc)
    return sc, s


def measurement(raw, ledger, world, s, label, teacher_id, schema="a9y-simulator-label-v1", supersedes=None):
    info = {"schema": schema, "ledger": ledger, "world": world, "raw": raw,
            "label": label, "scene_artifact_sha256": s["scene_digest"]}
    payload = canonical(info)
    req = {"ledger": ledger, "world": world, "raw": raw, "label": label,
           "teacher": {"id": teacher_id, "payload": payload.decode(), "sha256": sha_bytes(payload)}}
    if supersedes is not None:
        req["supersedes"] = supersedes
    return req


def call_apply(c, identity, raw, expect="ok"):
    return c.call("a9y-apply", expect=expect, id=INQUIRY, ledger=identity, world=identity, raw=raw)


def call_verify(c, identity, raw, receipt, expect="ok"):
    return c.call("a9y-verify", expect=expect, id=INQUIRY, ledger=identity, world=identity, raw=raw, receipt=receipt)


def exact_answer(result):
    answer = result.get("answer")
    need(answer is None or type(answer) is bool, "malformed tri-state prediction")
    return answer


def learning(status):
    l = status.get("learning")
    need(isinstance(l, dict) and isinstance(l.get("alive"), list), f"missing actual learning state: {status.get('status')}")
    return l


def table_predict(ops, candidate, world):
    """Independent finite program execution for attention validation.

    This consumes only actual verified raw program IDs and 14-cell tables,
    never a word-specific meaning or the implementation's predictions.
    """
    r = [b for b in world if b & 8]
    if not 1 <= len(r) <= 4 or len(world) > 4 or any(not 0 <= b < 16 for b in world):
        return None
    mask = candidate["mask"]
    need(len(mask) == 3 and all(m in (-1, 0, 1) for m in mask), "invalid ternary mask")
    count = sum(all(m == 0 or bool(b & (1 << i)) == (m > 0) for i, m in enumerate(mask)) for b in r)
    return ops[candidate["operator_id"]][sum(k + 1 for k in range(1, len(r))) + count]


class AttentionAudit:
    """Independent exact version space and max-min selection over all raw extensions.

    The separate factor audit independently enumerates the initial full raw
    structural/role inventory. This class uses the resulting runtime extension
    inventory to check every active step before further measurements.
    """
    def __init__(self, operators, extensions):
        self.ops = {o["id"]: o["table"] for o in operators}
        need(len(self.ops) == len(operators) and all(len(t) == 14 and all(type(y) is bool for y in t) for t in self.ops.values()),
             "invalid raw operator tables")
        self.raw = list(extensions)
        self.vectors = {canonical(x): tuple(table_predict(self.ops, x["program"], w) for w in TRAIN) for x in self.raw}
        need(len(self.raw) == len(self.vectors), "duplicate raw extensions")
        self.alive = set(self.vectors)
        self.seen = set()
        self.rows = []

    def next(self):
        groups = set(self.vectors[c] for c in self.alive)
        best = None
        for i in range(len(TRAIN)):
            if i in self.seen:
                continue
            yes = sum(g[i] for g in groups)
            score = min(yes, len(groups) - yes)
            if score and (best is None or score > best[0]):
                best = (score, i)
        return best[1] if best else None

    def observe(self, index, label):
        need(index == self.next(), "teacher was not asked exact independent attention choice")
        before = len(self.alive)
        self.seen.add(index)
        if label is not None:
            self.alive = {c for c in self.alive if self.vectors[c][index] == label}
        self.rows.append({"index": index, "label": label, "before": before, "after": len(self.alive)})
        need(bool(self.alive), "all extension models contradicted")

    def verify(self, status):
        l = learning(status)
        alive = [canonical(x) for x in l["alive"]]
        need(len(alive) == len(set(alive)) and set(alive) == self.alive, "exact raw extension survival inventory differs")
        need(l["raw_candidates"] == len(self.raw) and l["measured"] == len(self.rows), "raw or measurement denominator differs")
        need(l["behavior_classes"] == len({self.vectors[c] for c in self.alive}), "behavior quotient differs")
        need(l["next"] == self.next(), "active next index differs")
        if self.next() is not None:
            need(tuple(status["next_world"]) == TRAIN[self.next()], "active next world differs")


def correction(c, ident, old, reason, supersede):
    truth = "Negative" if old["truth"] == "Positive" else "Positive"
    extent = "FullNegativeCoverage" if truth == "Negative" else "WitnessedOccurrence"
    payload = canonical({"schema": "a9x-cell-v1", "event": old["event"], "truth": truth, "extent": extent})
    h = sha_bytes(payload)
    replacement = {"source": old["source"], "artifact": "a9x-cell-v1", "artifact_digest": h,
                   "evidence_locator": "cell", "event": old["event"], "truth": truth, "extent": extent}
    artifact = {"payload": payload.decode(), "digest": h}
    mutation = ({"op": "correct", "old": old["record_id"], "replacement": replacement, "artifact": artifact, "reason": reason}
                if supersede else {"op": "observe", "observation": replacement, "artifact": artifact})
    return c.call("evidence-apply", id=ident, mutation=mutation)


def preserve_learned(c, dest, out, observed):
    c.close()
    need(not dest.exists(), "learned destination already exists")
    before = graph_files(c.db.parent)
    shutil.copytree(c.db.parent, dest, ignore=shutil.ignore_patterns("*.idea.lock"))
    need(graph_files(dest) == before, "complete graph file/hash/mode preservation failed")
    db = dest / c.db.name
    native = subprocess.run([str(c.binary), str(db), "snapshot-audit"], check=True, capture_output=True, timeout=300)
    logical = json.loads(native.stdout)
    persist(out / "LEARNED-SNAPSHOT-AUDIT.json", logical)
    cold = Client(c.binary, db, out / "learned-cold")
    try:
        # Distinct process reload of every physical evaluation receipt, not one
        # representative frame. Verify both reconstructed result and receipt.
        for f, n, ident, receipt in observed:
            replay = call_apply(cold, ident, HOLD[f])
            need(replay == receipt, f"cold learned receipt differs frame {f}, index {n}")
            call_verify(cold, ident, HOLD[f], receipt)
    finally:
        cold.close()
    need(graph_files(dest) == before, "cold check changed learned graph bytes or file modes")
    persist(out / "LEARNED-GRAPH-MANIFEST.json", before)
    return {"logical_sha256": logical["logical_sha256"], "records": logical["records"],
            "nonlock_files": len(before), "exact_recovered_receipts": len(observed),
            "cold_rpc_calls": len(cold.rows), "physical_manifest_sha256": digest(before)}


def procedure_stale_control(binary, learned, out):
    """Independent disposable branch: modify a real operative A9j dependency.

    The query itself is unchanged, and the known same-label challenge does not
    alter a physical test scene. The old A9x/A9y pin must nevertheless stale.
    """
    root = out / "stale-procedure"
    root.mkdir()
    clone = root / "graph"
    original = graph_files(learned)
    shutil.copytree(learned, clone, ignore=shutil.ignore_patterns("*.idea.lock"))
    need(graph_files(clone) == original, "stale-procedure copy differs")
    changed = Client(binary, clone / "idea.grafeo", root, command="serve")
    try:
        before = changed.call("a9x-procedure-inventory")
        op = next((x for x in before["operators"] if x["id"] == "a9j:a9x-inq-q1"), None)
        need(op is not None and op["table"][0] is False, "required known earlier executable inquiry unavailable")
        req = {"world": {"universe": ["k0"], "restrictor": ["k0"], "scope": [], "complete_membership": True},
               "truth": False, "source": {"kind": "caller_attested", "measurement_id": "a9y-control-procedure-challenge",
                                           "complete_world_attested": True}, "supersedes": None}
        challenge = changed.call("procedural-challenge", id="a9x-inq-q1", feedback=req)
        need(challenge["status"] != "active", "operator challenge did not stale acquisition")
        after = changed.call("a9x-procedure-inventory")
        need(before["dependency_record_generation_sha256"] != after["dependency_record_generation_sha256"] and
             not any(x["id"] == op["id"] for x in after["operators"]), "current operator inventory did not revise")
        ident = f"a9y-actual-held-0-{FIXED_INDICES[0][1]}"
        call_apply(changed, ident, HOLD[0], expect="reject")
    finally:
        changed.close()
    need(graph_files(learned) == original, "stale control mutated preserved learned graph")
    # Keep exact changed graph branch separate from logs; do not package it or
    # infer correctness from this destructive branch.
    return {"stale_procedure_dependency_refused": True, "rpc_calls": len(changed.rows),
            "old_generation": before["dependency_record_generation_sha256"],
            "new_generation": after["dependency_record_generation_sha256"]}


def controls(c, sources, first_measurement, first_observed, report):
    results = []
    def mark(name):
        results.append(name)

    c.open()
    positive_id = "a9y-control-positive"
    ingest(c, (12,), positive_id, True)
    need(exact_answer(call_apply(c, positive_id, HOLD[0])) is True, "separate positive scene failed")
    mark("complete_positive_scene")
    negative_id = "a9y-control-negative"
    ingest(c, (15,), negative_id, True)
    need(exact_answer(call_apply(c, negative_id, HOLD[0])) is False, "separate negative scene failed")
    mark("complete_negative_scene")
    for name, raw in (
        ("unknown_quantifier", HOLD[0].replace("each", "most")),
        ("unknown_temporal_factor", HOLD[0].replace("enter", "walk")),
        ("unknown_alias", HOLD[0].replace("north bay", "unknown site")),
        ("extra_alias", HOLD[0].replace("north bay", "north bay south bay")),
        ("reordered_tokens", HOLD[0].replace("Did each", "each Did")),
        ("changed_punctuation", HOLD[0].replace("?", "!")),
    ):
        call_apply(c, positive_id, raw, expect="reject")
        mark(name)
    ident = "a9y-control-ambiguous-place"
    ingest(c, (12,), ident, True, alter=lambda x: x["manifest"]["aliases"].append(
        {"kind": "place", "id": x["manifest"]["places"][1], "text": "north bay"}))
    call_apply(c, ident, HOLD[0], expect="reject")
    mark("competing_grounded_place_alias")
    # Duplicate exact alias is rejected on ingestion, not silently coalesced.
    ident = "a9y-control-duplicate-alias"
    ingest(c, (12,), ident, True, alter=lambda x: x["manifest"]["aliases"].append(copy.deepcopy(x["manifest"]["aliases"][0])), expect="reject")
    mark("duplicate_grounded_class_alias")
    ident = "a9y-control-empty"
    ingest(c, (4,), ident, True)
    call_apply(c, ident, HOLD[0], expect="reject")
    mark("empty_restrictor")
    ident = "a9y-control-outsize"
    ingest(c, (12,) * 5, ident, True, expect="reject")
    mark("out_of_domain_scene")
    c.call("a9y-batch", expect="reject", id=INQUIRY, ledger=positive_id, world=positive_id,
           raw=HOLD[0], worlds=[[12]] * 4097)
    mark("batch_bound")
    ident = "a9y-control-partial"
    _, partial = ingest(c, (12,), ident, True, alter=lambda x: x["cells"].pop())
    need(partial.get("status") == "partial_observation_retained", "partial control did not retain actual partial observation")
    call_apply(c, ident, HOLD[0], expect="reject")
    mark("partial_explicit_negative_coverage")
    ident = "a9y-control-overlapping"
    def overlap(x):
        for cell in x["cells"]:
            e = cell["event"]
            if e["predicate"] == "a9x-occupancy" and e["time"] == "t2" and e["theme"] == x["manifest"]["places"][1]:
                cell["truth"], cell["extent"] = "Positive", "WitnessedOccurrence"
    ingest(c, (12,), ident, True, alter=overlap, expect="reject")
    call_apply(c, ident, HOLD[0], expect="reject")
    mark("physically_overlapping_occupancy")
    ident = "a9y-control-conflict"
    _, s = ingest(c, (12,), ident, True)
    old = next(e for e in s["evidence"] if e["event"]["predicate"] == "a9x-class-member")
    correction(c, ident, old, "authored unsuperseded conflicting simulator label", False)
    call_apply(c, ident, HOLD[0], expect="reject")
    mark("conflicting_A8_cell")

    # Exact receipt tamper, then actual correction of the required observation.
    rr = call_apply(c, positive_id, HOLD[0])
    tampered = copy.deepcopy(rr)
    tampered["answer"] = not rr["answer"]
    call_verify(c, positive_id, HOLD[0], tampered, expect="reject")
    mark("application_receipt_tamper")

    req = first_measurement
    prior = call_apply(c, positive_id, HOLD[0])
    first_label = req["label"]
    s = c.call("a9x-scene", ledger=req["ledger"], world=req["world"])
    new = measurement(EXT, req["ledger"], req["world"], s, first_label, "a9y-control-bad-teacher")
    new["teacher"]["payload"] += " "
    c.call("a9y-challenge", id=INQUIRY, request=new, expect="reject")
    need(call_apply(c, positive_id, HOLD[0]) == prior, "bad teacher changed activation")
    mark("teacher_payload_tamper_atomic")
    new = measurement(EXT, req["ledger"], req["world"], s, first_label, "a9y-control-bad-teacher-binding")
    forged = json.loads(new["teacher"]["payload"])
    forged["scene_artifact_sha256"] = "0" * 64
    encoded = canonical(forged)
    new["teacher"]["payload"], new["teacher"]["sha256"] = encoded.decode(), sha_bytes(encoded)
    c.call("a9y-challenge", id=INQUIRY, request=new, expect="reject")
    need(call_apply(c, positive_id, HOLD[0]) == prior, "wrong scene-bound teacher changed activation")
    mark("teacher_scene_binding_tamper_atomic")
    new = measurement(EXT, req["ledger"], req["world"], s, not first_label, "a9y-control-conflicting-teacher")
    conflict = c.call("a9y-challenge", id=INQUIRY, request=new)
    need(conflict["status"] == "contradictory_or_no_surviving_program", "unsuperseded teacher disagreement accepted")
    call_apply(c, positive_id, HOLD[0], expect="reject")
    mark("conflicting_teachers")
    same = measurement(EXT, req["ledger"], req["world"], s, first_label, "a9y-control-teacher-supersession",
                       supersedes=new["teacher"]["id"])
    revised = c.call("a9y-challenge", id=INQUIRY, request=same)
    need(revised["status"] == "eligible_for_activation" and revised["activation"] is None, "old activation survived teacher supersession")
    call_apply(c, positive_id, HOLD[0], expect="reject")
    mark("explicit_teacher_revision_stales_policy")
    active = c.call("a9y-activate", id=INQUIRY)
    need(active["status"] == "active_conditional_behavior", "revised exact factor activation not admitted")
    after = call_apply(c, positive_id, HOLD[0])
    need(exact_answer(after) == exact_answer(prior) and after != prior and active["activation"]["version"] == 1,
         "teacher supersession changed executable truth or failed to version")
    call_verify(c, positive_id, HOLD[0], prior, expect="reject")
    mark("reactivation_replays_and_invalidates_old_receipt")

    # Service bounded framing and explicit allowlist before stale controls.
    c.call("inspect", expect="reject")
    mark("strict_service_allowlist")
    c.call("a9y-status", expect="reject", id=INQUIRY, padding="x" * (MAX_REQUEST_BYTES + 8192))
    need(c.call("a9y-status", id=INQUIRY)["status"] == "active_conditional_behavior", "oversize framing corrupted next request")
    mark("service_oversize_framing")

    # Isolate a revoked *query* scene while the policy is still active.
    s = c.call("a9x-scene", ledger=positive_id, world=positive_id)
    old = next(e for e in s["evidence"] if e["event"]["predicate"] == "a9x-class-member")
    correction(c, positive_id, old, "authored query scene superseded instrument observation", True)
    call_apply(c, positive_id, HOLD[0], expect="reject")
    mark("revoked_query_scene_observation")

    # Source dependency stale independently of the A9y teacher. A9x is
    # reactivated with an equivalent teacher label but different policy pin.
    src = sources[0]
    h = next(e for e in src["history"] if type(e["label"]) is bool)
    src_scene = c.call("a9x-scene", ledger=h["ledger"], world=h["world"])
    need(src_scene["scene_digest"] == h["scene_digest"], "actual historical source scene differs")
    fresh = measurement(h["raw"], h["ledger"], h["world"], src_scene, h["label"], "a9y-control-source-policy-revision",
                        schema="a9x-simulator-label-v1", supersedes=h["teacher_id"])
    c.call("a9x-event-challenge", id=src["id"], request=fresh)
    c.call("a9x-event-activate", id=src["id"])
    changed = c.call("a9y-source-pin", id=src["id"])
    need(changed["activation_record_sha256"] != src["activation_record_sha256"], "source policy did not actually revise")
    f, n, ident, _ = first_observed
    call_apply(c, ident, HOLD[f], expect="reject")
    mark("stale_prior_A9x_policy_refused")
    report["actual_controls"] = results
    # Actual teaching-scene correction is verified in a separate clean branch
    # below; after the changed source pin this branch cannot isolate it.


def independent_scene_signature(s):
    """Cold A8 projection derived only from source observation cells."""
    manifest = s["manifest"]
    cells = [x for x in s["evidence"] if x["event"]["predicate"] != "a9x-manifest"]
    facts = {(x["event"]["predicate"], x["event"]["agent"], x["event"]["theme"], x["event"]["time"]):
             x["truth"] == "Positive" for x in cells}
    klass, place = manifest["classes"][0], manifest["places"][0]
    bits = []
    for obj in manifest["objects"]:
        b = 8 if facts[("a9x-class-member", obj, klass, "a9x-manifest")] else 0
        for i, t in enumerate(manifest["times"]):
            if facts[("a9x-occupancy", obj, place, t)]:
                b |= 1 << i
        bits.append(b)
    return tuple(sorted(bits)), cells


def validate_prior_scenes(c, pins):
    """Independently replay all pinned source root and measurement projections."""
    count = 0
    for p in pins:
        root = c.call("a9x-scene", ledger=p["root_scene_ledger"], world=p["root_scene_world"])
        need(root["scene_digest"] == p["root_scene_digest"] and root["revision"] == p["root_scene_revision"]
             and root["revision_digest"] == p["root_scene_revision_digest"], "root scene pin mismatch")
        b, cells = independent_scene_signature(root)
        need(b in TRAIN and type(teacher(p["raw"], root["manifest"], cells)) is bool, "source root projection invalid")
        count += 1
        for h in p["history"]:
            s = c.call("a9x-scene", ledger=h["ledger"], world=h["world"])
            need(s["scene_digest"] == h["scene_digest"] and s["revision"] == h["scene_revision"]
                 and s["revision_digest"] == h["scene_revision_digest"], "source history scene pin mismatch")
            bits, cells = independent_scene_signature(s)
            need(bits == tuple(h["world_signature"]) == TRAIN[h["index"]], "source exact world signature differs")
            y = teacher(h["raw"], s["manifest"], cells)
            need(y == h["label"], "prior independently projected simulator label differs")
            payload = measurement(h["raw"], h["ledger"], h["world"], s, y, h["teacher_id"], schema="a9x-simulator-label-v1")
            need(payload["teacher"]["sha256"] == h["teacher_sha256"], "prior teacher artifact digest differs")
            count += 1
    return count


def actual_ambiguity_control(binary, learned, out):
    """Acquire actual competing structural role assignments, not injected models.

    Preserves the main learned state and frozen five-frame denominator. The
    three distinct quantifier/temporal spellings in this new source trio no
    longer force role orientation by repeated raw factors. Learn the fourth
    phrase from the complete acquired operator inventory, then test the fixed
    [12] observed scene; all-enter and any-return predict opposite outcomes.
    """
    branch = out / "model-disagreement"
    branch.mkdir()
    clone = branch / "graph"
    original = graph_files(learned)
    shutil.copytree(learned, clone, ignore=shutil.ignore_patterns("*.idea.lock"))
    need(graph_files(clone) == original, "ambiguity branch differs from preserved learned state")
    c = Client(binary, clone / "idea.grafeo", branch)
    try:
        # Distinct raw A9x source with no shared phrase orientation clue.
        ident = "a9y-ambiguity-source-init"
        ingest(c, TRAIN[0], ident)
        status = c.call("a9x-event-start", id=AMB_SOURCE_ID, raw=AMB_SOURCE, ledger=ident, world=ident)
        ops = status["operators"]
        from itertools import product
        initial = [{"program": {"mask": list(mask), "operator_id": op["id"]}}
                   for mask in product((-1, 0, 1), repeat=3) for op in ops]
        audit = AttentionAudit(ops, initial)
        def verify_a9x(s):
            wrapped = {**s, "learning": {**s["learning"],
                       "alive": [{"program": candidate} for candidate in s["learning"]["alive"]]}}
            audit.verify(wrapped)
        verify_a9x(status)
        persist(branch / "AMBIGUITY-SOURCE-INITIAL-FREEZE.json", {"initial_source": status, "operators": ops, "raw": AMB_SOURCE})
        while (index := audit.next()) is not None:
            need(len(audit.rows) < 64, "ambiguity source active bound")
            ident = f"a9y-ambiguity-source-teach-{index}"
            sc, actual = ingest(c, TRAIN[index], ident)
            y = teacher(AMB_SOURCE, sc["manifest"], sc["cells"])
            need(type(y) is bool, "ambiguity source teacher unresolved")
            request = measurement(AMB_SOURCE, ident, ident, actual, y, ident + "-teacher", schema="a9x-simulator-label-v1")
            status = c.call("a9x-event-observe", id=AMB_SOURCE_ID, request=request)
            audit.observe(index, y)
            verify_a9x(status)
        need({r["label"] for r in audit.rows} == {True, False}, "ambiguity source lacks both labels")
        active = c.call("a9x-event-activate", id=AMB_SOURCE_ID)
        need(active["status"] == "active_conditional_behavior", "ambiguity source did not activate")
        source_count = len(audit.rows)
        source_pin = c.call("a9y-source-pin", id=AMB_SOURCE_ID)
        source_ids = [SOURCE_IDS[0], SOURCE_IDS[1], AMB_SOURCE_ID]
        pins = [c.call("a9y-source-pin", id=id) for id in source_ids[:2]] + [source_pin]
        ident = "a9y-ambiguity-factor-init"
        ingest(c, TRAIN[0], ident)
        start = c.call("a9y-start", id=AMB_INQUIRY, source_ids=source_ids, raw=AMB_EXT,
                       ledger=ident, world=ident)
        need(start["source_pins"] == pins and start["operators"] == ops, "ambiguity source policy dependencies not exact")
        need({m["shape"]["swap"] for m in start["structural"]["models"]} == {False, True},
             "prospective genuine role ambiguity did not arise")
        audit = AttentionAudit(ops, start["extension"])
        audit.verify(start)
        persist(branch / "AMBIGUITY-FACTOR-INITIAL-FREEZE.json", {"source_pins": pins, "initial": start})
        status = start
        while (index := audit.next()) is not None:
            need(len(audit.rows) < 64, "ambiguity factor active bound")
            ident = f"a9y-ambiguity-factor-teach-{index}"
            sc, actual = ingest(c, TRAIN[index], ident)
            y = teacher(AMB_EXT, sc["manifest"], sc["cells"])
            need(type(y) is bool, "ambiguity factor teacher unresolved")
            request = measurement(AMB_EXT, ident, ident, actual, y, ident + "-teacher")
            status = c.call("a9y-observe", id=AMB_INQUIRY, request=request)
            audit.observe(index, y)
            audit.verify(status)
        need({r["label"] for r in audit.rows} == {True, False}, "ambiguity factor lacks both labels")
        active = c.call("a9y-activate", id=AMB_INQUIRY)
        need(active["status"] == "active_conditional_behavior", "ambiguity factor did not activate")
        audit.verify(active)
        roles = {m["model"]["shape"]["swap"] for m in active["learning"]["alive"]}
        need(roles == {False, True}, "role ambiguity lost at activation")
        persist(branch / "AMBIGUITY-CONTROL-FREEZE.json", {"source": source_pin, "start": start, "active": active,
                "witness": AMB_WITNESS, "query": AMB_QUERY, "attention": audit.rows})
        ident = "a9y-ambiguity-query-witness"
        ingest(c, AMB_WITNESS, ident, True)
        receipt = c.call("a9y-apply", id=AMB_INQUIRY, ledger=ident, world=ident, raw=AMB_QUERY)
        need(receipt["status"] == "abstain_model_disagreement" and exact_answer(receipt) is None,
             "genuine compatible model disagreement was not specifically withheld")
        need(receipt["world_signature"] == list(AMB_WITNESS) and len(receipt["binding_inventory"]["hits"]) == 2,
             "disagreement not on fixed complete grounded unique-alias observation")
        candidates = receipt["candidate_inventory"]
        tables = {o["id"]: o["table"] for o in ops}
        need(candidates and {table_predict(tables, candidate, AMB_WITNESS) for candidate in candidates} == {False, True},
             "actual admitted raw interpretations do not independently disagree")
        c.call("a9y-verify", id=AMB_INQUIRY, ledger=ident, world=ident, raw=AMB_QUERY, receipt=receipt)
        c.close()
        c.open()
        again = c.call("a9y-apply", id=AMB_INQUIRY, ledger=ident, world=ident, raw=AMB_QUERY)
        need(again == receipt, "cold disagreement receipt changed")
    finally:
        c.close()
    need(graph_files(learned) == original, "ambiguity branch mutated preserved learned graph")
    return {"actual_learned_model_disagreement_refused": True,
            "source_active_labels": source_count, "factor_active_labels": len(audit.rows),
            "structural_models_retained": len(start["structural"]["models"]),
            "extension_models_retained": len(active["learning"]["alive"]),
            "both_role_assignments_retained": True, "fixed_grounded_witness": AMB_WITNESS,
            "both_executable_answer_polarities": True, "cold_receipt_exact": True,
            "receipt_sha256": receipt["receipt_sha256"], "rpc_calls": len(c.rows)}


def teaching_stale_control(binary, learned, out, first_measurement, first_observed):
    branch = out / "stale-teaching"
    branch.mkdir()
    clone = branch / "graph"
    original = graph_files(learned)
    shutil.copytree(learned, clone, ignore=shutil.ignore_patterns("*.idea.lock"))
    need(graph_files(clone) == original, "teaching-stale copy differs")
    c = Client(binary, clone / "idea.grafeo", branch)
    try:
        req = first_measurement
        ident = req["world"]
        s = c.call("a9x-scene", ledger=req["ledger"], world=ident)
        old = next(e for e in s["evidence"] if e["event"]["predicate"] == "a9x-class-member")
        correction(c, req["ledger"], old, "authored teaching scene superseded instrument observation", True)
        f, n, ident, _ = first_observed
        call_apply(c, ident, HOLD[f], expect="reject")
    finally:
        c.close()
    need(graph_files(learned) == original, "teaching stale changed preserved learned state")
    return {"stale_A9y_teaching_observation_refused": True, "rpc_calls": len(c.rows)}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("binary", type=Path)
    p.add_argument("db", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("--learned-copy", type=Path, required=True)
    p.add_argument("--freeze", type=Path, required=True)
    p.add_argument("--batch-size", type=int, default=len(TEST))
    a = p.parse_args()
    binary, db, out, dest = (x.resolve() for x in (a.binary, a.db, a.out, a.learned_copy))
    need(1 <= a.batch_size <= 4096, "batch limit")
    need(db.parent != dest and not dest.exists(), "learned copy must be independent and absent")
    need(db.parent not in out.parents and db.parent != out and db.parent not in dest.parents,
         "output/learned paths cannot be inside graph family")
    candidate_freeze = json.loads(a.freeze.read_text())
    need(canonical(build_manifest(binary, db)) == canonical(candidate_freeze), "candidate or inputs changed after freeze")
    out.mkdir(parents=True, exist_ok=False)
    persist(out / "FROZEN-ACTUAL-CANDIDATE.json", candidate_freeze)
    persist(out / "FROZEN-DENOMINATOR.json", candidate_freeze["denominator"])
    report = {"schema": "a9y-actual-store-composition-v1", "simulator_only": True, "new_corpus": False,
              "independent_human_test": False, "actual_candidate_sha256": file_sha(a.freeze),
              "frames": [], "whole_frame_heldout_teaching": 0}
    c = Client(binary, db, out)
    try:
        inventory = c.call("a9x-procedure-inventory")
        ops = inventory["operators"]
        need(len(ops) == len({x["id"] for x in ops}) and len(ops) >= 7 and all(x.get("evidence_id") for x in ops),
             "complete seven-or-more independently proof-linked raw operators unavailable")
        need(inventory["complete_inventory_replayed"] and inventory["independent_program_proofs_replayed_this_request"],
             "initial complete source proof replay not attested")
        pins = [c.call("a9y-source-pin", id=id) for id in SOURCE_IDS]
        for id, raw, pin in zip(SOURCE_IDS, BASE, pins):
            need(pin["id"] == id and pin["raw"] == raw and pin["operators"] == ops and
                 pin["operator_inventory_sha256"] == inventory["inventory_sha256"], "prior source pin mismatch")
            need(pin["alive"] and pin["history"] and pin["activation_record_sha256"], "missing authenticated source policy")
        persist(out / "SOURCE-PINS-FREEZE.json", {"inventory": inventory, "sources": pins})
        report["independently_cold_projected_prior_A8_scenes"] = validate_prior_scenes(c, pins)
        initial = "a9y-actual-init"
        ingest(c, TRAIN[0], initial)
        start = c.call("a9y-start", id=INQUIRY, source_ids=list(SOURCE_IDS), raw=EXT, ledger=initial, world=initial)
        need(start["source_pins"] == pins and start["operators"] == ops, "root failed to retain exact complete source dependency inventory")
        structural = start["structural"]
        need(len(structural["alternatives"]) > 0 and len(structural["models"]) > 0, "missing full structural inventory")
        audit = AttentionAudit(ops, start["extension"])
        audit.verify(start)
        persist(out / "FULL-RAW-MODEL-FREEZE.json", start)
        # A new raw factor may not answer prematurely; this is preactivation
        # refusal, not evidence that the final admitted grammar disagrees.
        call_apply(c, initial, EXT, expect="reject")
        state = start
        measurements = []
        while (index := audit.next()) is not None:
            need(len(measurements) < 64, "measurement cap")
            need(learning(state)["next"] == index and tuple(state["next_world"]) == TRAIN[index], "active selection differs")
            ident = f"a9y-actual-teach-{index}"
            sc, actual = ingest(c, TRAIN[index], ident)
            y = teacher(EXT, sc["manifest"], sc["cells"])
            need(type(y) is bool, "teacher incomplete label on complete actual scene")
            req = measurement(EXT, ident, ident, actual, y, ident + "-teacher")
            state = c.call("a9y-observe", id=INQUIRY, request=req)
            measurements.append(req)
            audit.observe(index, y)
            audit.verify(state)
            print("A9y selected label", index, y, "remaining raw", len(audit.alive), flush=True)
        need({r["label"] for r in measurements} == {False, True}, "both measured outcomes required")
        need(state["status"] == "eligible_for_activation", "exact complete evidence did not permit activation")
        active = c.call("a9y-activate", id=INQUIRY)
        need(active["status"] == "active_conditional_behavior", "actual factor activation failed")
        audit.verify(active)
        persist(out / "ACQUISITION-FREEZE.json", {"active": active, "attention": audit.rows, "measurement_count": len(measurements)})
        # Acquisition is frozen before any heldout query. No heldout frame is
        # measured, taught, or made an A9x root.
        report.update({"source_operators": len(ops), "source_raw_candidates": [len(pin["alive"]) for pin in pins],
                       "structural_product": len(structural["alternatives"]), "structural_retained": len(structural["models"]),
                       "new_factor_raw_candidates": len(start["extension"]), "new_factor_retained_models": len(audit.alive),
                       "actual_A8_teaching_labels": len(measurements), "acquisition_freeze_sha256": file_sha(out / "ACQUISITION-FREEZE.json")})
        observed = []
        for f, raw in enumerate(HOLD):
            # Ingest only the 20 preselected actual scenes. The *first fixed
            # scene* supplies a real grounded alias cover to the typed batch;
            # none of the other 3,545 signatures are claimed physically attested.
            indices = [j for i, j in FIXED_INDICES if i == f]
            obs = {}
            rows = []
            for n in indices:
                ident = f"a9y-actual-held-{f}-{n}"
                sc, actual_scene = ingest(c, TEST[n], ident, True)
                y = teacher(raw, sc["manifest"], sc["cells"])
                need(type(y) is bool, "fixed scene teacher unsupported")
                receipt = call_apply(c, ident, raw)
                call_verify(c, ident, raw, receipt)
                observed.append((f, n, ident, receipt))
                obs[n] = {"index": n, "ledger": ident, "scene_digest": actual_scene["scene_digest"], "teacher_label": y,
                          "answer": exact_answer(receipt), "receipt_sha256": receipt["receipt_sha256"]}
            need(sum(o["teacher_label"] for o in obs.values()) == 2, "frozen physical teacher polarity denominator changed")
            anchor = obs[indices[0]]["ledger"]
            for i in range(0, len(TEST), a.batch_size):
                block = TEST[i:i + a.batch_size]
                batch = c.call("a9y-batch", id=INQUIRY, ledger=anchor, world=anchor, raw=raw, worlds=[list(w) for w in block])
                need(isinstance(batch.get("results"), list) and len(batch["results"]) == len(block), "batch result denominator differs")
                need(batch.get("actual_A8_occupancy_attested_for_batch", False) is False and
                     batch.get("actual_a8_occupancy_attested_for_batch", False) is False, "typed batch falsely claimed physical observation")
                for w, result in zip(block, batch["results"]):
                    need(result["world"] == list(w), "ordered batch world differs")
                    actual = exact_answer(result)
                    y = label_signature(raw, w)
                    need(type(y) is bool, "reference teacher incomplete")
                    rows.append((w, y, actual))
            need(len(rows) == len(TEST), "complete heldout denominator not evaluated")
            for n in indices:
                need(rows[n][2] == obs[n]["answer"], "physical and typed predictions differ on exact signature")
            frame = {"frame": f, "raw": raw, "denominator": len(rows),
                     "answered": sum(a is not None for w, y, a in rows),
                     "correct": sum(y == a for w, y, a in rows),
                     "wrong_answered": sum(a is not None and a != y for w, y, a in rows),
                     "batch_results_sha256": digest(rows), "actual_A8_observed": list(obs.values()),
                     "actual_A8_correct": sum(o["answer"] == o["teacher_label"] for o in obs.values())}
            report["frames"].append(frame)
            print("A9y heldout combination", f, frame["correct"], "/", frame["denominator"], "physical", frame["actual_A8_correct"], "/ 4", flush=True)
        need(len(observed) == 20, "actual A8 scene denominator incomplete")
        report["learned_private_copy"] = preserve_learned(c, dest, out, observed)
        report["candidate_factor_ambiguity"] = actual_ambiguity_control(binary, dest, out)
        # Assessment after preservation, with all adversarial branches
        # separated from the current learned graph.
        controls(c, pins, measurements[0], observed[0], report)
        c.close()
        report["teaching_stale"] = teaching_stale_control(binary, dest, out, measurements[0], observed[0])
        report["procedure_stale"] = procedure_stale_control(binary, dest, out)
        report["actual_controls"].extend(["actual_learned_model_disagreement", "stale_A9y_teaching_observation", "stale_proof_linked_procedure"])
        report["actual_controls_passed"] = len(report["actual_controls"])
        report["batch_signature_denominator"] = sum(x["denominator"] for x in report["frames"])
        report["batch_correct"] = sum(x["correct"] for x in report["frames"])
        report["batch_answered"] = sum(x["answered"] for x in report["frames"])
        report["batch_wrong_answered"] = sum(x["wrong_answered"] for x in report["frames"])
        report["actual_A8_heldout_scenes"] = len(observed)
        report["actual_A8_heldout_correct"] = sum(x["actual_A8_correct"] for x in report["frames"])
        report["rpc_calls"] = len(c.rows)
        report["peak_child_rss_kib"] = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        report["authored_pilot_gate_pass"] = (
            report["batch_correct"] == report["batch_signature_denominator"] == 17730
            and report["actual_A8_heldout_correct"] == report["actual_A8_heldout_scenes"] == 20
            and report["batch_wrong_answered"] == 0
        )
        persist(out / "SUMMARY.json", report)
        print(json.dumps(report, indent=2, sort_keys=True), flush=True)
    finally:
        c.close()


if __name__ == "__main__":
    main()
