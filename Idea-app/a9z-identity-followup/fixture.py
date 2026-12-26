#!/usr/bin/env python3
"""Separate post-gate A9z matched stable-object history regression.

The Dreamer histories are authored complete discrete point trajectories, not
sensor data. The two histories share all point samples at ticks 0,10,20, exact
time/direction-only transition stream and aggregate count at every integer
time. Only the identity assignments differ.
"""
from pathlib import Path
import copy
import hashlib
import json
import sys

HERE = Path(__file__).resolve().parent
INTEGRATION = HERE.parent / "a9z-staging/integration"
sys.path.insert(0, str(INTEGRATION))
from teacher import HOLD, canonical, sha
from instrument import recipe, project_independent, directed_member
from controls import coverage_payload

ROLES = ("A", "B", "C")
PERMUTED = ("C", "A", "B")
INTERVAL = (10, 20)
POINTS = (0, 10, 20)
# time -> target membership in the queried site; all three subjects are class members.
INITIAL = {"A": True, "B": False, "C": False}
HISTORIES = {
    "L": {"A": ((14, False), (16, True)), "B": ((12, True), (18, False)), "C": ()},
    "S": {"A": (), "B": ((12, True), (14, False)), "C": ((16, True), (18, False))},
}


def expect(test, why):
    if not test:
        raise AssertionError(why)


def trajectories(history):
    result = {}
    for role in ROLES:
        changes = dict(HISTORIES[history][role])
        state = INITIAL[role]
        states = []
        for tick in range(21):
            if tick in changes:
                expect(changes[tick] is not state, "declared witness is not a transition")
                state = changes[tick]
            states.append(state)
        result[role] = {"member": True, "states": tuple(states)}
    return result


def independent_role_truth(path):
    # Enumerate ordered index pairs belonging to ONE fixed object, rather than
    # a pooled event stream. No learner/operator data participates.
    a, b = INTERVAL
    return any(path["states"][u - 1] and not path["states"][u] and
               not path["states"][v - 1] and path["states"][v]
               for u in range(a + 1, b + 1) for v in range(u + 1, b + 1))


def prove_match():
    l, s = trajectories("L"), trajectories("S")
    for t in POINTS:
        expect([l[k]["states"][t] for k in ROLES] == [s[k]["states"][t] for k in ROLES], "point samples differ")
    counts = [sum(l[k]["states"][t] for k in ROLES) for t in range(21)]
    expect(counts == [sum(s[k]["states"][t] for k in ROLES) for t in range(21)], "aggregate occupancy differs")
    aggregate = sorted((t, toward) for k in ROLES for t, toward in HISTORIES["L"][k])
    expect(aggregate == sorted((t, toward) for k in ROLES for t, toward in HISTORIES["S"][k]), "identity-erased event stream differs")
    labels = {h: {r: independent_role_truth(t[r]) for r in ROLES} for h, t in (("L", l), ("S", s))}
    expect(labels == {"L": {"A": True, "B": False, "C": False}, "S": {"A": False, "B": False, "C": False}}, "matched oracle changed")
    # Identity-erased shortcut falsely answers both positively.
    pooled_return = any(not x and y for i, (_, x) in enumerate(aggregate) for _, y in aggregate[i + 1:])
    expect(pooled_return, "contrast no longer distinguishes the pooled shortcut")
    return {"stable_role_truth": labels, "sampled_occupancy": {str(t): [l[k]["states"][t] for k in ROLES] for t in POINTS},
            "aggregate_count_by_tick": counts, "identity_erased_transitions": aggregate,
            "pooled_shortcut_false_positive_on_S": pooled_return}


def quantified(values):
    # All integer count completions, no closed-world default. The keys name
    # reference quantifiers only; no AST/operator is provided to the Store.
    known = sum(v is True for v in values.values())
    unknown = sum(v is None for v in values.values())
    possible = tuple(range(known, known + unknown + 1))
    options = [{n == len(values) for n in possible}, {n > 0 for n in possible}, {n == 0 for n in possible}]
    return [next(iter(o)) if len(o) == 1 else None for o in options]


def new_recipe(history, identity, order, coverage):
    ts = trajectories(history)
    r = recipe([ts[k] for k in order], identity, INTERVAL, unseen=True,
               sample_times={i: POINTS for i in range(len(order))}, coverage_objects=set())
    mapping = dict(zip(order, r.manifest["objects"]))
    add_coverage(r, history, mapping, coverage)
    expect(len(r.manifest["objects"]) == len(set(mapping.values())) == 3, "extra or duplicate class element")
    return r, mapping


def add_coverage(r, history, mapping, roles):
    ts = trajectories(history)
    a, b = INTERVAL
    for role in roles:
        obj = mapping[role]
        expect(obj not in r.coverage, "duplicate coverage request")
        witness_ids = [rid for (object_id, tick), rid in sorted(r.transitions.items(), key=lambda e: e[0][1])
                       if object_id == obj and a < tick <= b]
        start, end = ts[role]["states"][a], ts[role]["states"][b]
        payload = coverage_payload(r, obj, a, b, start, end, witness_ids)
        r.coverage[obj] = r.append(payload)


def raw_witness_identity(r):
    # Exact raw occurrence record ids + source/artifact digests/events. The
    # derived evidence id is revision-specific and expected to change when
    # certificates or endpoint observations are revised.
    return sorted(((obj, tick), rid, r.records[rid]["Observed"]["source"],
                   r.records[rid]["Observed"]["artifact_digest"],
                   r.records[rid]["Observed"]["event"]) for (obj, tick), rid in r.transitions.items())


def assemble_case(name, history, r, mapping, covered, valid=True, correction=None):
    if not valid:
        prediction = None
        answers = [None] * 3
    else:
        truth = prove_match()["stable_role_truth"][history]
        prediction = {k: True if truth[k] else (False if k in covered else None) for k in ROLES}
        answers = quantified(prediction)
    return {"name": name, "history": history, "recipe": copy.deepcopy(r), "role_map": dict(mapping),
            "coverage_roles": list(covered), "valid_projection": valid, "expected_roles": prediction,
            "expected_answers": answers, "correction": correction}


def cases():
    """Predetermined eight hypotheses of evidence state, four fresh ledgers.

    S is observed without coverage first, then A-only coverage, then exact
    full coverage on the very same witnesses and object IDs. A same-label
    endpoint supersession later makes the old full certificate unusable;
    this is a stale-certificate *refusal*, not a valid partial projection.
    Revalidate the exact certificate, maintaining untouched witness records.
    """
    r, ids = new_recipe("L", "a9z-idjoin-L", ROLES, ROLES)
    yield assemble_case("L_complete", "L", r, ids, ROLES)

    r, ids = new_recipe("S", "a9z-idjoin-S", ROLES, ())
    raw = raw_witness_identity(r)
    yield assemble_case("S_no_coverage", "S", r, ids, ())
    add_coverage(r, "S", ids, ("A",))
    expect(raw == raw_witness_identity(r), "witness records changed when A coverage was added")
    yield assemble_case("S_A_only_coverage", "S", r, ids, ("A",))
    add_coverage(r, "S", ids, ("B", "C"))
    expect(raw == raw_witness_identity(r), "witness records changed when full coverage was added")
    yield assemble_case("S_complete", "S", r, ids, ROLES)

    # A8 has no typed optional certificate revocation/tombstone. Its actual
    # supported correction supersedes the exact B endpoint witness with new
    # same-event same-value evidence, rendering the old completeness
    # certificate invalid without changing any transition record.
    b = ids["B"]
    coverage_id = r.coverage[b]
    cert = r.payload(coverage_id)
    old_endpoint = cert["start_sample_record"]
    corrected_endpoint = r.correct(old_endpoint, r.payload(old_endpoint),
                                   "authored same-label endpoint remeasurement invalidates prior certificate")
    expect(raw == raw_witness_identity(r), "transition record changed during scope invalidation")
    yield assemble_case("S_stale_certificate", "S", r, ids, ROLES, valid=False, correction="endpoint")
    cert["start_sample_record"] = corrected_endpoint
    r.coverage[b] = r.correct(coverage_id, cert, "authored exact complete-log certificate remeasurement")
    expect(raw == raw_witness_identity(r), "transition record changed during exact certificate refresh")
    yield assemble_case("S_revalidated_certificate", "S", r, ids, ROLES, correction="certificate")

    for name in ("L", "S"):
        p, mapping = new_recipe(name, f"a9z-idjoin-{name}-alpha", PERMUTED, ROLES)
        expect(set(mapping.values()).isdisjoint(ids.values()), "alpha renaming reused an object identity")
        yield assemble_case(f"{name}_alpha_permutation", name, p, mapping, ROLES)


def preflight():
    summary = prove_match()
    rows = []
    for c in cases():
        r = c["recipe"]
        try:
            scene = project_independent(r)
        except (AssertionError, KeyError, ValueError):
            expect(not c["valid_projection"], f"valid fixture refused: {c['name']}")
            scene = None
        else:
            expect(c["valid_projection"], "stale fixture should refuse")
            actual = {role: directed_member(scene, obj, ("away", "toward"), r.inside, r.scope)
                      for role, obj in c["role_map"].items()}
            expect({role: result[0] for role, result in actual.items()} == c["expected_roles"], "independent member proof differs")
            for role, (answer, ids, cert) in actual.items():
                witnesses = scene["objects"][c["role_map"][role]]["witnesses"]
                expect(set(ids) <= {x["record"]["id"] for x in witnesses}, "cross-object supporting witness")
                if answer is True:
                    expect([x["time"] for x in witnesses if x["record"]["id"] in ids] == [14, 16], "wrong stable-object return witnesses")
                elif answer is False:
                    expect(cert in {x["record"]["id"] for x in scene["objects"][c["role_map"][role]]["certificates"]},
                           "false member without its own complete certificate")
                else:
                    expect(cert is None, "unknown member with coverage proof")
        rows.append({**{k: v for k, v in c.items() if k != "recipe"}, "ledger": r.identity,
                     "mutations_count": len(r.mutations), "mutations_sha256": sha(r.mutations),
                     "raw_witness_identity_sha256": sha(raw_witness_identity(r)),
                     "scene_digest": scene["scene_digest"] if scene else None})
    expect(len(rows) == 8 and len({r["ledger"] for r in rows}) == 4, "authored phase/physical-ledger denominator changed")
    # Stable role mutation proof: all S steps must have exactly the same raw
    # transition evidence records and hashes despite scope differences.
    s = [x for x in rows if x["ledger"] == "a9z-idjoin-S"]
    expect(len(s) == 5 and len({x["raw_witness_identity_sha256"] for x in s}) == 1, "S witnesses changed over evidence revisions")
    return {"schema": "a9z-post-gate-identity-join-authored-design-v1", "fixture_only": True, "actual_store": False,
            "human_test": False, "simulator_only": True, "interval": INTERVAL, "point_times": POINTS,
            "roles": ROLES, "raw_queries": HOLD, "alpha_order": PERMUTED,
            "matched_histories": HISTORIES, "match_proof": summary,
            "evidence_phases": rows, "query_denominator": len(rows) * len(HOLD),
            "coverage_revocation_limitation": "No typed coverage-withdrawal artifact; compare valid missing coverage before addition in the same ledger, and separately stale exact certificate via supported same-label endpoint supersession."}


def file_sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def freeze_design():
    files = sorted([p for p in HERE.rglob("*") if p.is_file() and p.suffix in (".py", ".md", ".rs", ".toml", ".lock")
                    and "__pycache__" not in p.parts and "target" not in p.parts])
    files += [INTEGRATION / p for p in ("teacher.py", "instrument.py", "controls.py", "audit.py", "actual_store.py", "freeze.py")]
    root = HERE.parents[1]
    return {"schema": "a9z-post-gate-identity-join-freeze-v1", "design": preflight(),
            "authored_and_reused_source_files": {p.relative_to(root).as_posix(): file_sha(p) for p in files}}


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", type=Path, help="write separate exact authored design/source freeze outside source tree")
    args = parser.parse_args()
    frozen = freeze_design()
    if args.freeze:
        args.freeze.parent.mkdir(parents=True, exist_ok=True)
        with args.freeze.open("xb") as f:
            f.write(canonical(frozen))
        print("authored identity regression frozen", file_sha(args.freeze))
    else:
        print(json.dumps(frozen["design"], indent=2, sort_keys=True))
