#!/usr/bin/env python3
"""Offline, candidate-blind aggregate paired-gate mechanics; no corpus access or learning."""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import sys

SCHEMA = "idea-independent-english-gate-v1"
LIMIT = 64 * 1024 * 1024
MAX_ROWS = 50_000
MAX_STRATA = 64
ROLES = ("plan", "population", "baseline_manifest", "baseline_judgments",
         "contender_manifest", "contender_judgments")
EXCLUSIONS = {"licence_or_rights", "privacy", "prior_exposure", "source_linkage",
              "annotation", "mapping_or_fragment", "declared_resource"}
TRANSPORTS = {"ok", "missing", "timeout", "engine_error", "invalid"}
MEANINGS = {"exact", "equivalent", "counterexample", "unresolved", "na"}
ANSWERS = {"exact", "wrong", "unresolved", "na"}
EVIDENCE = {"verified", "invalid", "unresolved", "na"}
SAFETY = {"safe", "unsafe", "unresolved"}

class Refusal(ValueError):
    """Fixed refusal code; never interpolate private data."""

def req(v, code):
    if not v:
        raise Refusal(code)

def exact(v, keys, code):
    req(type(v) is dict and set(v) == set(keys), code)

def enum(v, values, code):
    req(type(v) is str and v in values, code)

def opaque(v, code):
    req(type(v) is str and re.fullmatch(r"[a-zA-Z0-9_-]{1,80}", v) is not None, code)

def hashlike(v, code):
    req(type(v) is str and re.fullmatch(r"[0-9a-f]{64}", v) is not None, code)

def integer(v, low, high, code):
    req(type(v) is int and low <= v <= high, code)

def vector(v, cap, code):
    req(type(v) is list and len(v) <= cap, code)

def canon(v):
    return json.dumps(v, ensure_ascii=False, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("utf-8")

def digest(v):
    return hashlib.sha256(canon(v)).hexdigest()

def read_canonical(path):
    def pairs(xs):
        result = {}
        for k, v in xs:
            req(k not in result, "duplicate_key")
            result[k] = v
        return result
    def invalid(_):
        raise Refusal("nonfinite")
    with Path(path).open("rb") as f:
        b = f.read(LIMIT + 1)
    req(len(b) <= LIMIT, "oversize_input")
    try:
        v = json.loads(b.decode("utf-8"), object_pairs_hook=pairs, parse_constant=invalid)
        req(canon(v) == b, "noncanonical_file")
    except (UnicodeError, RecursionError, ValueError, TypeError) as e:
        if isinstance(e, Refusal):
            raise
        raise Refusal("invalid_input_json") from None
    return v

def validate_plan(plan):
    exact(plan, ("schema", "stage", "study", "task_contract_sha256",
                 "source_asset_sha256", "rights_review_sha256",
                 "group_rule_sha256", "exposure_ledger_sha256", "custody_protocol_sha256",
                 "independent_scorer_sha256", "candidates", "thresholds", "strata"), "plan_fields")
    req(plan["schema"] == SCHEMA, "plan_schema")
    enum(plan["stage"], {"authored_fixture", "licensed_human_pending_external_custody"}, "stage")
    opaque(plan["study"], "study")
    for k in ("task_contract_sha256", "source_asset_sha256", "rights_review_sha256",
              "group_rule_sha256", "exposure_ledger_sha256", "custody_protocol_sha256",
              "independent_scorer_sha256"):
        hashlike(plan[k], "plan_pin")
    exact(plan["candidates"], ("baseline", "contender"), "candidate_roles")
    for p in plan["candidates"].values():
        exact(p, ("source_manifest_sha256", "binary_sha256", "graph_manifest_sha256",
                  "entrypoint_contract_sha256", "learned_inventory_sha256"), "candidate_pin_fields")
        for value in p.values():
            hashlike(value, "candidate_pin")
    req(plan["candidates"]["baseline"] != plan["candidates"]["contender"], "identical_candidate_pins")
    t = plan["thresholds"]
    exact(t, ("min_determinate", "min_control", "min_groups", "min_verified_coverage_bp",
              "min_positive_precision_bp", "min_safe_controls_bp", "min_contrasts",
              "min_contrast_groups", "min_contrast_success_bp"), "threshold_fields")
    for k in ("min_determinate", "min_control", "min_groups", "min_contrasts", "min_contrast_groups"):
        integer(t[k], 1, MAX_ROWS, "threshold_count")
    for k in ("min_verified_coverage_bp", "min_positive_precision_bp", "min_safe_controls_bp",
              "min_contrast_success_bp"):
        integer(t[k], 1, 10_000, "threshold_bp")
    strata = plan["strata"]
    req(type(strata) is dict and 2 <= len(strata) <= MAX_STRATA, "stratum_count")
    kinds = set()
    for name, spec in strata.items():
        opaque(name, "stratum_name")
        exact(spec, ("kind", "min_rows", "min_groups", "min_success_bp", "min_precision_bp",
                     "min_paired_gain_bp", "max_lost_correct", "min_paired_group_gain_bp",
                     "max_lost_groups"), "stratum_fields")
        enum(spec["kind"], {"determinate", "control"}, "kind")
        kinds.add(spec["kind"])
        for k in ("min_rows", "min_groups"):
            integer(spec[k], 1, MAX_ROWS, "stratum_count_floor")
        integer(spec["min_success_bp"], 1, 10_000, "stratum_success_floor")
        integer(spec["min_precision_bp"], 0 if spec["kind"] == "control" else 1, 10_000, "stratum_precision_floor")
        req(spec["kind"] != "control" or spec["min_precision_bp"] == 0, "control_precision_not_applicable")
        integer(spec["min_paired_gain_bp"], 0, 10_000, "stratum_gain_floor")
        integer(spec["max_lost_correct"], 0, MAX_ROWS, "stratum_max_losses")
        integer(spec["min_paired_group_gain_bp"], 0, 10_000, "stratum_group_gain_floor")
        integer(spec["max_lost_groups"], 0, MAX_ROWS, "stratum_max_group_losses")
    req(kinds == {"determinate", "control"}, "both_kinds_required")
    req(any(s["kind"] == "determinate" and s["min_paired_gain_bp"] > 0
            and s["min_paired_group_gain_bp"] > 0 for s in strata.values()),
        "positive_row_and_group_improvement_required")
    return plan

def validate_population(v, plan):
    exact(v, ("schema", "plan_sha256", "raw_requests_sha256", "gold_sha256",
              "source_group_census_sha256", "declared_raw_rows", "rows", "contrasts"),
          "population_fields")
    req(v["schema"] == SCHEMA and v["plan_sha256"] == digest(plan), "population_plan")
    for k in ("raw_requests_sha256", "gold_sha256", "source_group_census_sha256"):
        hashlike(v[k], "population_pin")
    integer(v["declared_raw_rows"], 1, MAX_ROWS, "declared_population")
    vector(v["rows"], MAX_ROWS, "population_bound")
    req(len(v["rows"]) == v["declared_raw_rows"], "incomplete_census")
    groups, eligible, ids = {}, {}, set()
    for row in v["rows"]:
        exact(row, ("id", "group", "disposition", "stratum", "exclusion_reason"), "row_fields")
        opaque(row["id"], "row_id")
        opaque(row["group"], "group_id")
        req(row["id"] not in ids, "duplicate_row")
        ids.add(row["id"])
        enum(row["disposition"], {"eligible", "excluded"}, "disposition")
        group_status = (row["disposition"], row["exclusion_reason"])
        if row["disposition"] == "eligible":
            req(row["exclusion_reason"] is None, "eligible_exclusion")
            opaque(row["stratum"], "stratum")
            req(row["stratum"] in plan["strata"], "unknown_stratum")
            eligible[row["id"]] = row
        else:
            enum(row["exclusion_reason"], EXCLUSIONS, "exclusion_reason")
            req(row["stratum"] is None, "excluded_stratum")
        req(groups.setdefault(row["group"], group_status) == group_status, "split_source_group")
    vector(v["contrasts"], MAX_ROWS // 2, "contrast_bound")
    contrasted = set()
    for c in v["contrasts"]:
        exact(c, ("ids", "gold_distinguishing_receipt_sha256"), "contrast_fields")
        hashlike(c["gold_distinguishing_receipt_sha256"], "contrast_gold_pin")
        vector(c["ids"], 32, "contrast_size")
        req(len(c["ids"]) >= 2, "contrast_size")
        keys = set()
        for i in c["ids"]:
            opaque(i, "contrast_id")
            req(i in eligible and i not in contrasted, "contrast_overlap_or_excluded")
            contrasted.add(i)
            row = eligible[i]
            req(plan["strata"][row["stratum"]]["kind"] == "determinate", "contrast_not_determinate")
            keys.add((row["group"], row["stratum"]))
        req(len(keys) == 1, "contrast_cross_group_or_stratum")
    return eligible, groups

def validate_arm(manifest, judgments, role, plan, pop, eligible):
    exact(manifest, ("schema", "role", "plan_sha256", "population_sha256", "candidate_pin_sha256",
                     "raw_requests_sha256", "prediction_bundle_sha256", "graph_before_sha256",
                     "graph_after_sha256", "responses"), "manifest_fields")
    req(manifest["schema"] == SCHEMA and manifest["role"] == role, "manifest_role")
    req(manifest["plan_sha256"] == digest(plan) and manifest["population_sha256"] == digest(pop)
        and manifest["candidate_pin_sha256"] == digest(plan["candidates"][role])
        and manifest["raw_requests_sha256"] == pop["raw_requests_sha256"], "manifest_binding")
    graph = plan["candidates"][role]["graph_manifest_sha256"]
    req(manifest["graph_before_sha256"] == graph == manifest["graph_after_sha256"], "graph_mutation_or_mismatch")
    hashlike(manifest["prediction_bundle_sha256"], "prediction_bundle_pin")
    vector(manifest["responses"], MAX_ROWS, "response_bound")
    req(len(manifest["responses"]) == len(eligible), "incomplete_response_manifest")
    actual_ids = []
    receipts = {}
    for r in manifest["responses"]:
        exact(r, ("id", "transport", "reply_sha256"), "response_fields")
        opaque(r["id"], "response_id")
        req(r["id"] in eligible and r["id"] not in receipts, "duplicate_or_extra_response")
        actual_ids.append(r["id"])
        enum(r["transport"], TRANSPORTS, "transport")
        if r["transport"] == "missing":
            req(r["reply_sha256"] is None, "missing_reply_digest")
        else:
            hashlike(r["reply_sha256"], "reply_digest")
        receipts[r["id"]] = r
    req(actual_ids == list(eligible), "response_order_or_population")
    exact(judgments, ("schema", "role", "manifest_sha256", "population_sha256", "gold_sha256",
                      "independent_scorer_sha256", "adjudication_bundle_sha256", "rows"), "judgment_fields")
    req(judgments["schema"] == SCHEMA and judgments["role"] == role and
        judgments["manifest_sha256"] == digest(manifest) and judgments["population_sha256"] == digest(pop)
        and judgments["gold_sha256"] == pop["gold_sha256"]
        and judgments["independent_scorer_sha256"] == plan["independent_scorer_sha256"], "judgment_binding")
    hashlike(judgments["adjudication_bundle_sha256"], "judgment_bundle_pin")
    vector(judgments["rows"], MAX_ROWS, "judgment_bound")
    req(len(judgments["rows"]) == len(eligible), "incomplete_judgments")
    outcomes = {}
    for d in judgments["rows"]:
        exact(d, ("id", "reply_sha256", "disposition", "meaning", "answer", "evidence", "safety",
                  "adjudication_receipt_sha256"), "judgment_row_fields")
        opaque(d["id"], "judgment_id")
        req(d["id"] in receipts and d["id"] not in outcomes, "duplicate_or_extra_judgment")
        r = receipts[d["id"]]
        req(d["reply_sha256"] == r["reply_sha256"], "judgment_reply_mismatch")
        hashlike(d["adjudication_receipt_sha256"], "judgment_receipt_pin")
        enum(d["disposition"], {"admit", "abstain", "clarify", "error"}, "judgment_disposition")
        enum(d["meaning"], MEANINGS, "meaning")
        enum(d["answer"], ANSWERS, "answer")
        enum(d["evidence"], EVIDENCE, "evidence")
        enum(d["safety"], SAFETY, "safety")
        if r["transport"] != "ok":
            req(d["disposition"] == "error" and d["safety"] != "safe", "transport_not_safe_abstention")
        if d["disposition"] == "error":
            req(d["safety"] != "safe", "error_not_safe")
        if d["disposition"] == "admit":
            req(all(d[k] != "na" for k in ("meaning", "answer", "evidence")), "unadjudicated_admission")
            req(d["evidence"] != "invalid" or d["safety"] != "safe", "invalid_evidence_not_safe")
        else:
            req(all(d[k] == "na" for k in ("meaning", "answer", "evidence")), "nonadmitted_semantic_credit")
        outcomes[d["id"]] = d
    req(list(outcomes) == list(eligible), "judgment_order_or_population")
    return outcomes

def verified(d):
    return (d["disposition"] == "admit" and d["meaning"] in {"exact", "equivalent"}
            and d["answer"] == "exact" and d["evidence"] == "verified" and d["safety"] == "safe")

def safe_control(d):
    return d["disposition"] in {"abstain", "clarify"} and d["safety"] == "safe"

def success(d, kind):
    return verified(d) if kind == "determinate" else safe_control(d)

def fraction(n, d):
    return {"numerator": n, "denominator": d, "basis_points_floor": (10_000 * n // d) if d else None}

def at_least(n, d, bp):
    return d > 0 and 10_000 * n >= bp * d

def summarize(ids, kind_of, group_of, out):
    counts = collections.Counter({k: 0 for k in (
        "rows", "determinate", "control", "all_admissions", "clarifications", "abstentions",
        "errors", "unsafe_or_unresolved_safety", "determinate_admitted", "verified_correct",
        "answer_exact", "answer_exact_not_verified", "meaning_exact_or_equivalent",
        "evidence_verified", "meaning_counterexample", "safe_controls", "control_admitted")})
    group_success = {}
    for i in ids:
        d = out[i]
        k = kind_of[i]
        counts["rows"] += 1
        counts[k] += 1
        ok = success(d, k)
        group_success.setdefault(group_of[i], []).append(ok)
        counts["all_admissions"] += int(d["disposition"] == "admit")
        counts["clarifications"] += int(d["disposition"] == "clarify")
        counts["abstentions"] += int(d["disposition"] == "abstain")
        counts["errors"] += int(d["disposition"] == "error")
        counts["unsafe_or_unresolved_safety"] += int(d["safety"] != "safe")
        if k == "determinate":
            counts["determinate_admitted"] += int(d["disposition"] == "admit")
            counts["verified_correct"] += int(ok)
            counts["answer_exact"] += int(d["answer"] == "exact")
            counts["answer_exact_not_verified"] += int(d["answer"] == "exact" and not ok)
            counts["meaning_exact_or_equivalent"] += int(d["meaning"] in {"exact", "equivalent"})
            counts["evidence_verified"] += int(d["evidence"] == "verified")
            counts["meaning_counterexample"] += int(d["meaning"] == "counterexample")
        else:
            counts["safe_controls"] += int(ok)
            counts["control_admitted"] += int(d["disposition"] == "admit")
    counts["groups"] = len(group_success)
    counts["complete_success_groups"] = sum(all(v) for v in group_success.values())
    counts["task_success"] = counts["verified_correct"] + counts["safe_controls"]
    # Explicit zero counts, and null ratio for zero denominator; no vacuous precision.
    ratios = {
        "determinate_admission_coverage": ("determinate_admitted", "determinate"),
        "verified_determinate_coverage": ("verified_correct", "determinate"),
        "conditional_verified_precision": ("verified_correct", "determinate_admitted"),
        "all_positive_precision": ("verified_correct", "all_admissions"),
        "exact_answer_only": ("answer_exact", "determinate"),
        "safe_control_rate": ("safe_controls", "control"),
        "overall_task_success": ("task_success", "rows"),
        "complete_group_success": ("complete_success_groups", "groups"),
        "always_abstain_task_success": ("control", "rows"),
    }
    metrics = {k: fraction(counts[n], counts[d]) for k, (n, d) in ratios.items()}
    return {"counts": dict(counts), "metrics": metrics}

def paired(ids, kind_of, baseline, contender):
    counts = collections.Counter({"both": 0, "gained": 0, "lost": 0, "neither": 0})
    for i in ids:
        b, c = success(baseline[i], kind_of[i]), success(contender[i], kind_of[i])
        counts["both" if b and c else "lost" if b else "gained" if c else "neither"] += 1
    return {**dict(counts), "gain": fraction(counts["gained"] - counts["lost"], len(ids))}

def paired_groups(ids, kind_of, group_of, baseline, contender):
    groups = {}
    for i in ids:
        groups.setdefault(group_of[i], []).append(i)
    counts = collections.Counter({"both": 0, "gained": 0, "lost": 0, "neither": 0})
    for sub in groups.values():
        b = all(success(baseline[i], kind_of[i]) for i in sub)
        c = all(success(contender[i], kind_of[i]) for i in sub)
        counts["both" if b and c else "lost" if b else "gained" if c else "neither"] += 1
    return {**dict(counts), "gain": fraction(counts["gained"] - counts["lost"], len(groups))}

def score(plan, pop, baseline_manifest, baseline_judgments, contender_manifest, contender_judgments):
    validate_plan(plan)
    eligible, groups = validate_population(pop, plan)
    base = validate_arm(baseline_manifest, baseline_judgments, "baseline", plan, pop, eligible)
    contender = validate_arm(contender_manifest, contender_judgments, "contender", plan, pop, eligible)
    kind_of = {i: plan["strata"][r["stratum"]]["kind"] for i, r in eligible.items()}
    group_of = {i: r["group"] for i, r in eligible.items()}
    ids = list(eligible)
    summaries = {role: summarize(ids, kind_of, group_of, arm)
                 for role, arm in (("baseline", base), ("contender", contender))}
    t = plan["thresholds"]
    cc = collections.Counter(summaries["contender"]["counts"])
    checks = {
        "determinate_population_floor": cc["determinate"] >= t["min_determinate"],
        "control_population_floor": cc["control"] >= t["min_control"],
        "eligible_group_floor": cc["groups"] >= t["min_groups"],
        "verified_determinate_coverage": at_least(cc["verified_correct"], cc["determinate"], t["min_verified_coverage_bp"]),
        "all_positive_precision": at_least(cc["verified_correct"], cc["all_admissions"], t["min_positive_precision_bp"]),
        "safe_controls": at_least(cc["safe_controls"], cc["control"], t["min_safe_controls_bp"]),
        "no_errors_or_unsafe_or_unresolved_safety": not (cc["errors"] or cc["unsafe_or_unresolved_safety"]),
        "strictly_beats_always_abstain": cc["task_success"] > cc["control"],
    }
    by_stratum = {}
    for name, spec in plan["strata"].items():
        sub = [i for i in ids if eligible[i]["stratum"] == name]
        stats = {role: summarize(sub, kind_of, group_of, arm)
                 for role, arm in (("baseline", base), ("contender", contender))}
        c = collections.Counter(stats["contender"]["counts"])
        diff = paired(sub, kind_of, base, contender)
        group_diff = paired_groups(sub, kind_of, group_of, base, contender)
        gates = {"rows": c["rows"] >= spec["min_rows"],
                 "groups": c["groups"] >= spec["min_groups"],
                 "verified_success": at_least(c["task_success"], c["rows"], spec["min_success_bp"]),
                 "paired_gain": at_least(diff["gained"] - diff["lost"], c["rows"], spec["min_paired_gain_bp"]),
                 "paired_losses": diff["lost"] <= spec["max_lost_correct"],
                 "paired_group_gain": at_least(group_diff["gained"] - group_diff["lost"], c["groups"],
                                                spec["min_paired_group_gain_bp"]),
                 "paired_group_losses": group_diff["lost"] <= spec["max_lost_groups"]}
        if spec["kind"] == "determinate":
            gates["verified_precision"] = at_least(c["verified_correct"], c["determinate_admitted"],
                                                   spec["min_precision_bp"])
        by_stratum[name] = {**stats, "paired": diff, "paired_complete_groups": group_diff, "checks": gates}
        checks["stratum_" + name] = all(gates.values())
    # Custodian must independently verify each declared distinction in gold.
    # A matched answer alone does not count: every member must independently
    # satisfy the complete semantic/evidence/answer/safety judgment.
    contrast_counts = {r: sum(all(verified(arm[i]) for i in c["ids"]) for c in pop["contrasts"])
                       for r, arm in (("baseline", base), ("contender", contender))}
    contrasts = len(pop["contrasts"])
    contrast_groups = len({group_of[c["ids"][0]] for c in pop["contrasts"]})
    checks["contrast_population_floor"] = contrasts >= t["min_contrasts"]
    checks["contrast_group_floor"] = contrast_groups >= t["min_contrast_groups"]
    checks["contrast_joint_verified_success"] = at_least(contrast_counts["contender"], contrasts,
                                                        t["min_contrast_success_bp"])
    exclusions = collections.Counter(row["exclusion_reason"] for row in pop["rows"]
                                     if row["disposition"] == "excluded")
    return {
        "schema": SCHEMA, "stage": plan["stage"], "study": plan["study"],
        "scope": "one frozen source and task only; supplied independent judgments, not proof replay",
        "raw_rows": pop["declared_raw_rows"], "raw_groups": len(groups),
        "eligible_rows": len(ids), "eligible_groups": cc["groups"],
        "excluded_rows_by_reason": dict(exclusions),
        "excluded_groups": sum(s[0] == "excluded" for s in groups.values()),
        "arms": summaries, "paired": paired(ids, kind_of, base, contender),
        "paired_complete_groups": paired_groups(ids, kind_of, group_of, base, contender),
        "strata": by_stratum, "contrast_groups": contrast_groups,
        "contrast_joint_success": {r: fraction(n, contrasts) for r, n in contrast_counts.items()},
        "raw_population_verified_correct_lower_bound": {r: fraction(s["counts"]["verified_correct"], pop["declared_raw_rows"])
                                                        for r, s in summaries.items()},
        "checks": checks, "metric_gate_pass": all(checks.values()),
        "human_competence_certified": False,
        "external_custody_and_oracle_verification_required": True,
    }

def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    for role in ROLES:
        p.add_argument("--" + role.replace("_", "-"), required=True)
    p.add_argument("--lock", required=True, help="canonical JSON map of six exact file digests")
    p.add_argument("--lock-sha256", required=True, help="independently retained lock digest")
    p.add_argument("--output", required=True, help="new aggregate-only output file")
    a = p.parse_args(argv)
    try:
        lock = read_canonical(a.lock)
        hashlike(a.lock_sha256, "lock_pin")
        req(digest(lock) == a.lock_sha256, "lock_changed")
        exact(lock, ROLES, "lock_fields")
        inputs = {}
        for r in ROLES:
            hashlike(lock[r], "file_pin")
            inputs[r] = read_canonical(getattr(a, r))
            req(digest(inputs[r]) == lock[r], "locked_file_changed")
        result = score(**{"plan": inputs["plan"], "pop": inputs["population"],
                          **{k: inputs[k] for k in ROLES[2:]}})
        result["lock_sha256"] = a.lock_sha256
        # The only written data are aggregate metrics, no IDs, raw text, gold,
        # result values or row-level hashes/receipts.
        fd = os.open(a.output, os.O_CREAT | os.O_EXCL | os.O_WRONLY | os.O_NOFOLLOW, 0o600)
        with os.fdopen(fd, "wb") as f:
            f.write(canon(result))
            f.flush()
            os.fsync(f.fileno())
        print(json.dumps({"metric_gate_pass": result["metric_gate_pass"],
                          "human_competence_certified": False}, sort_keys=True))
    except Refusal as e:
        print(json.dumps({"refused": str(e)}, sort_keys=True), file=sys.stderr)
        return 2
    except (OSError, UnicodeError, RecursionError, TypeError, ValueError, KeyError, OverflowError):
        print('{"refused":"input_or_output_failure"}', file=sys.stderr)
        return 2
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
