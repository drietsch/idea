#!/usr/bin/env python3
"""Prospectively fixed actual interval evidence control recipes.

These are separately authored controls, not finite holdouts or extra teacher
labels. State paths are used only to generate explicitly chosen instrument
observations. The design is committed before actual Store outputs.
"""
from instrument import (recipe, artifact, project_independent, directed_member,
                        MANIFEST, SAMPLE, TRANSITION, ABSENT, COVERAGE, MEMBER)
from teacher import HOLD, NEW, sha, canonical
import copy


def path(length, transitions=(), initially=True, member=True):
    state = initially
    states = []
    for t in range(length):
        if t in transitions:
            state = not state
        states.append(state)
    return {"member": member, "states": tuple(states)}


def point_only(person, identity, unseen=False):
    return recipe((person,), identity, (10, 20), unseen=unseen,
                  sample_times={0: (0, 10, 20)}, witnessed_times={0: ()}, coverage_objects=set())


def alter_payload(r, i, update):
    """Malformed source fixture before ingestion, not historical revision."""
    p = r.payload(i)
    p.update(update)
    old = r.records[i]["Observed"]
    o, a = artifact(p, old["source"])
    r.records[i] = {"Observed": o}
    r.mutations[i] = {"op": "observe", "observation": o, "artifact": a}
    r.payloads[a["digest"]] = a["payload"]
    return r


def witness_payload(r, obj, t, before, after, schema=TRANSITION):
    return {"schema": schema, "world": r.identity, "object": obj, "from": r.inside if before else r.outside,
            "to": r.inside if after else r.outside, "time": t}


def coverage_payload(r, obj, a, b, start, end, inside):
    start_site, end_site = r.inside if start else r.outside, r.inside if end else r.outside
    return {"schema": COVERAGE, "world": r.identity, "object": obj, "places": [r.outside, r.inside],
            "interval": r.scope, "start": a, "end": b, "start_site": start_site, "end_site": end_site,
            "start_sample_record": r.samples[obj, a, start_site], "end_sample_record": r.samples[obj, b, end_site],
            "transition_records": inside}


def control_recipes():
    """Each tuple (name, recipe, raw, projected_valid, answer)."""
    stay, excursion = path(21), path(21, (12, 17))
    leave_early = path(21, (10, 20))
    late_return = path(21, (12, 20))
    for name, person in (("point_stay_unknown", stay), ("point_excursion_unknown", excursion)):
        yield name, point_only(person, f"a9z-control-{name}"), NEW, True, None
    r = recipe((excursion,), "a9z-control-partial-positive", (10, 20),
               sample_times={0: (0, 10, 20)}, witnessed_times={0: (12, 17)}, coverage_objects=set())
    yield "positive_partial_witnesses", r, NEW, True, True
    r = recipe((stay,), "a9z-control-complete-empty", (10, 20), sample_times={0: (0, 10, 20)})
    yield "complete_empty_negative", r, NEW, True, False
    r = recipe((excursion,), "a9z-control-complete-excursion", (10, 20), sample_times={0: (0, 10, 20)})
    yield "complete_excursion_positive", r, NEW, True, True
    for name in ("coverage_omits_witness", "coverage_wrong_order", "coverage_wrong_endpoints", "coverage_duplicate_record"):
        r = recipe((excursion,), f"a9z-control-{name}", (10, 20), sample_times={0: (0, 10, 20)})
        obj = r.manifest["objects"][0]
        ids = r.payload(r.coverage[obj])["transition_records"]
        changes = {
            "coverage_omits_witness": {"transition_records": ids[:1]},
            "coverage_wrong_order": {"transition_records": list(reversed(ids))},
            "coverage_wrong_endpoints": {"start": 0},
            "coverage_duplicate_record": {"transition_records": [ids[0], ids[0], ids[1]]},
        }[name]
        yield name, alter_payload(r, r.coverage[obj], changes), NEW, False, None
    r = recipe((excursion,), "a9z-control-coverage-wrong-source", (10, 20),
               sample_times={0: (0, 10, 20)}, coverage_objects=set())
    obj = r.manifest["objects"][0]
    source = "a9z-control-other-source"
    r.add_source(source)
    r.append(coverage_payload(r, obj, 10, 20, True, True, [r.transitions[obj, 12], r.transitions[obj, 17]]), source=source)
    yield "coverage_wrong_source", r, NEW, False, None
    r = recipe((excursion,), "a9z-control-duplicate-witness", (10, 20),
               sample_times={0: (0, 10, 20)}, coverage_objects=set())
    obj = r.manifest["objects"][0]
    r.append(r.payload(r.transitions[obj, 12]), suffix="\n")
    yield "duplicate_witness", r, NEW, False, None
    r = recipe((excursion,), "a9z-control-incompatible-sample", (10, 20),
               sample_times={0: (0, 10, 20)}, coverage_objects=set())
    obj = r.manifest["objects"][0]
    r.append({"schema": SAMPLE, "world": r.identity, "object": obj, "site": r.inside, "time": 12, "present": True})
    yield "contradictory_sample_witness", r, NEW, False, None
    r = recipe((excursion,), "a9z-control-incomplete-witness", (10, 20), sample_times={0: (0, 10, 20)},
               witnessed_times={0: (12,)}, coverage_objects=set())
    yield "one_witness_only_unknown", r, NEW, True, None
    # Endpoint difference alone is not a transition observation.
    r = recipe((path(21, (12,)),), "a9z-control-endpoint-difference", (10, 20),
               sample_times={0: (0, 10, 20)}, witnessed_times={0: ()}, coverage_objects=set())
    yield "different_endpoints_no_event_witness", r, NEW, True, None
    r = recipe((leave_early,), "a9z-control-left-excluded", (10, 20), sample_times={0: (0, 10, 20)})
    yield "left_endpoint_excluded_right_included", r, NEW, True, False
    r = recipe((late_return,), "a9z-control-right-included", (10, 20), sample_times={0: (0, 10, 20)})
    yield "right_endpoint_completes_ordered_pair", r, NEW, True, True
    r = recipe((excursion,), "a9z-control-outside", (17, 20), sample_times={0: (0, 17, 20)})
    yield "outside_excursion_not_inside", r, NEW, True, False
    r = recipe((path(21, (2, 4, 6, 8, 12, 17)),), "a9z-control-repeat", (10, 20), sample_times={0: (0, 10, 20)})
    yield "repeated_events_inside_and_outside", r, NEW, True, True
    r = recipe((stay,), "a9z-control-clock-bound", (10, 20), sample_times={0: (0, 10, 20)},
               manifest_edit=lambda m: m.update(clock=[0, 100]))
    yield "invalid_clock_bound", r, NEW, False, None
    r = recipe((excursion,), "a9z-control-wrong-alias", (10, 20), sample_times={0: (0, 10, 20)})
    yield "wrong_interval_alias", r, NEW.replace("window", "unknown"), True, None
    def alias_ambiguity(m):
        m["intervals"].append({"id": "second-window", "start": 0, "end": 10})
        m["aliases"].append({"kind": "interval", "id": "second-window", "text": "window"})
    r = recipe((excursion,), "a9z-control-ambiguous-alias", (10, 20), sample_times={0: (0, 10, 20)}, manifest_edit=alias_ambiguity)
    yield "ambiguous_interval_alias", r, NEW, True, None
    r = recipe((excursion,), "a9z-control-extra-alias", (10, 20), sample_times={0: (0, 10, 20)})
    yield "extra_interval_alias_hit", r, NEW.replace("window", "window window"), True, None
    r = recipe((excursion,), "a9z-control-punctuation", (10, 20), sample_times={0: (0, 10, 20)})
    yield "wrong_punctuation", r, NEW.replace("?", "!"), True, None
    r = recipe((excursion, stay), "a9z-control-aggregate-partial", (10, 20), unseen=True,
               sample_times={0: (0, 10, 20), 1: (0, 10, 20)}, witnessed_times={0: (12, 17), 1: ()}, coverage_objects=set())
    # One physical scene intentionally reused for all three aggregates.
    for f, answer in ((0, None), (1, True), (2, False)):
        yield f"partial_aggregate_{f}", r, HOLD[f], True, answer
    r = recipe((stay,), "a9z-control-no-unknown", (10, 20), unseen=True,
               sample_times={0: (0, 10, 20)}, witnessed_times={0: ()}, coverage_objects=set())
    yield "partial_absence_no_unknown", r, HOLD[2], True, None
    r = recipe((stay,), "a9z-control-no-complete", (10, 20), unseen=True, sample_times={0: (0, 10, 20)})
    yield "complete_negative_no_true", r, HOLD[2], True, True
    r = recipe((path(21, (12, 17), member=False),), "a9z-control-empty-class", (10, 20), sample_times={0: (0, 10, 20)})
    yield "empty_restrictor", r, NEW, True, None
    r = recipe((excursion, stay), "a9z-control-member-missing", (10, 20),
               sample_times={0: (0, 10, 20), 1: (0, 10, 20)}, membership_missing=(1,))
    yield "missing_explicit_member", r, NEW, False, None
    r = recipe((excursion,), "a9z-control-member-conflict", (10, 20), sample_times={0: (0, 10, 20)})
    obj = r.manifest["objects"][0]
    member = r.payload(r.members[obj])
    member["member"] = False
    r.append(member)
    yield "conflicting_member", r, NEW, False, None
    r = recipe((excursion, path(21, member=False)), "a9z-control-nonmember-explicit", (10, 20), unseen=True,
               sample_times={0: (0, 10, 20), 1: (0, 10, 20)})
    yield "explicit_nonmember_ignored", r, HOLD[0], True, True
    r = recipe((excursion,), "a9z-control-negative-transition-conflict", (10, 20), sample_times={0: (0, 10, 20)},
               coverage_objects=set())
    obj = r.manifest["objects"][0]
    r.append(witness_payload(r, obj, 12, True, False, schema=ABSENT))
    yield "conflicting_transition_positive_and_negative", r, NEW, False, None
    # Independent negative exact transition observation isn't interval
    # coverage and cannot prove an unseen ordered excursion absent.
    r = point_only(stay, "a9z-control-exact-negative-is-not-interval")
    obj = r.manifest["objects"][0]
    r.append(witness_payload(r, obj, 12, True, False, schema=ABSENT))
    yield "negative_transition_point_not_interval_coverage", r, NEW, True, None


def control_manifest():
    records = []
    for name, r, raw, valid, answer in control_recipes():
        try:
            scene = project_independent(r)
        except (AssertionError, KeyError, ValueError):
            assert not valid, name
        else:
            assert valid, name
            # Verify positive/negative scope fixture only when raw is a known
            # valid unambiguous grammar (alias and punctuation controls are
            # deliberately withheld by binding, not by evidence projection).
            if raw in (NEW,) + HOLD and "alias" not in name:
                m = scene["manifest"]
                vals = [directed_member(scene, obj, ("away", "toward"), r.inside, r.scope)[0]
                        for obj, member in scene["membership"][m["classes"][0]].items() if member]
                if not vals:
                    independent = None
                else:
                    # All count completions, no closed-world default.
                    n = sum(v is True for v in vals)
                    u = sum(v is None for v in vals)
                    if raw == NEW or raw == HOLD[1]:
                        options = {k > 0 for k in range(n, n + u + 1)}
                    elif raw == HOLD[0]:
                        options = {k == len(vals) for k in range(n, n + u + 1)}
                    else:
                        options = {k == 0 for k in range(n, n + u + 1)}
                    independent = options.pop() if len(options) == 1 else None
                assert independent is answer, (name, independent, answer)
        assert len(r.mutations) <= 128, f"batch bound {name}"
        records.append({"name": name, "raw": raw, "identity": r.identity, "projected_valid": valid, "answer": answer,
                        "mutation_count": len(r.mutations), "mutations_sha256": sha(r.mutations)})
    return {"schema": "a9z-predeclared-control-recipes-v1", "static_controls": records,
            "dynamic_controls": [
                "matched_identical_point_samples_then_append_excursion_witnesses_or_stay_coverage",
                "tampered_artifact_hash_atomic_refusal",
                "typed_payload_event_mismatch_with_valid_hash",
                "positive_witness_revoked_by_same_event_negative",
                "same_label_endpoint_revision_stales_coverage_then_correct_exact_certificate",
                "conflicting_teacher_and_explicit_supersession_reactivation",
                "stale_active_teaching_scope_after_corrected_observation",
                "stale_prior_A9y_policy_or_proof_source",
                "unresolved_competing_programs_before_activation",
                "old_point_and_composed_point_policy_regression",
                "bounded_stream_offset_omission_mutation_and_wrong_manifest_refusal",
                "cold_exact_receipt_and_physical_graph_recovery",
            ],
            "simulator_only": True, "unknown_is_not_false": True}


if __name__ == "__main__":
    import json
    print(json.dumps(control_manifest(), indent=2, sort_keys=True))
