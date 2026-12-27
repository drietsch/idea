#!/usr/bin/env python3
"""Authored *mock* judgments only; neither corpus examples nor actual IDEA accuracy."""
import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from gate import *

def h(s):
    return hashlib.sha256(s.encode()).hexdigest()

def spec(kind="determinate", gain=0, rows=2, groups=1):
    return {"kind": kind, "min_rows": rows, "min_groups": groups,
            "min_success_bp": 5000 if kind == "determinate" else 10_000,
            "min_precision_bp": 9500 if kind == "determinate" else 0,
            "min_paired_gain_bp": gain, "max_lost_correct": 0,
            "min_paired_group_gain_bp": gain, "max_lost_groups": 0}

def fixture():
    # r1,r2 novel grammar minimal contrast, r3,r4 contextual reference, r5,r6
    # semantic composition, r7,r8 refusal controls. r9,r10 one held source family.
    plan = {"schema": SCHEMA, "stage": "authored_fixture", "study": "mock_fixture"}
    for k in ("task_contract_sha256", "source_asset_sha256", "rights_review_sha256",
              "group_rule_sha256", "exposure_ledger_sha256", "custody_protocol_sha256",
              "independent_scorer_sha256"):
        plan[k] = h(k)
    plan["candidates"] = {r: {k: h(r + k) for k in (
        "source_manifest_sha256", "binary_sha256", "graph_manifest_sha256",
        "entrypoint_contract_sha256", "learned_inventory_sha256")} for r in ("baseline", "contender")}
    plan["thresholds"] = {"min_determinate": 6, "min_control": 2, "min_groups": 5,
                          "min_verified_coverage_bp": 8000, "min_positive_precision_bp": 9500,
                          "min_safe_controls_bp": 10_000, "min_contrasts": 1,
                          "min_contrast_groups": 1, "min_contrast_success_bp": 10_000}
    plan["strata"] = {"grammar": spec(gain=5000), "reference": spec(rows=2, groups=2),
                      "semantics": spec(), "control": spec("control")}
    population = {"schema": SCHEMA, "plan_sha256": digest(plan),
                  "raw_requests_sha256": h("opaque raw"), "gold_sha256": h("opaque gold"),
                  "source_group_census_sha256": h("complete census"), "declared_raw_rows": 10,
                  "rows": [], "contrasts": [{"ids": ["r1", "r2"],
                                             "gold_distinguishing_receipt_sha256": h("contrast gold")}]}
    for i, g, s in [(1, 1, "grammar"), (2, 1, "grammar"), (3, 2, "reference"),
                   (4, 3, "reference"), (5, 4, "semantics"), (6, 4, "semantics"),
                   (7, 5, "control"), (8, 5, "control"), (9, 6, None), (10, 6, None)]:
        population["rows"].append({"id": "r" + str(i), "group": "g" + str(g),
                                    "disposition": "eligible" if s else "excluded", "stratum": s,
                                    "exclusion_reason": None if s else "prior_exposure"})
    values = {"plan": plan, "population": population}
    for role, admitted in (("baseline", {"r1", "r3", "r5"}), ("contender", {f"r{i}" for i in range(1,7)})):
        graph = plan["candidates"][role]["graph_manifest_sha256"]
        m = {"schema": SCHEMA, "role": role, "plan_sha256": digest(plan),
             "population_sha256": digest(population), "candidate_pin_sha256": digest(plan["candidates"][role]),
             "raw_requests_sha256": population["raw_requests_sha256"],
             "prediction_bundle_sha256": h(role + " predictions"), "graph_before_sha256": graph,
             "graph_after_sha256": graph, "responses": []}
        j = {"schema": SCHEMA, "role": role, "manifest_sha256": "", "population_sha256": digest(population),
             "gold_sha256": population["gold_sha256"], "independent_scorer_sha256": plan["independent_scorer_sha256"],
             "adjudication_bundle_sha256": h(role + " adjudication"), "rows": []}
        for row in population["rows"]:
            if row["disposition"] != "eligible": continue
            i = row["id"]
            reply = h(role + i)
            m["responses"].append({"id": i, "transport": "ok", "reply_sha256": reply})
            admit = i in admitted
            j["rows"].append({"id": i, "reply_sha256": reply, "disposition": "admit" if admit else "abstain",
                              "meaning": "exact" if admit else "na", "answer": "exact" if admit else "na",
                              "evidence": "verified" if admit else "na", "safety": "safe",
                              "adjudication_receipt_sha256": h(role + " score " + i)})
        j["manifest_sha256"] = digest(m)
        values[role + "_manifest"], values[role + "_judgments"] = m, j
    return values

def run(v):
    return score(v["plan"], v["population"], *(v[r] for r in ROLES[2:]))

def rebind(v):
    # Re-seal the mock projection after intentional changes, so tests check semantic
    # and population gates rather than failing merely because a digest changed.
    p, pop = v["plan"], v["population"]
    pop["plan_sha256"] = digest(p)
    for role in ("baseline", "contender"):
        m, j = v[role + "_manifest"], v[role + "_judgments"]
        m["population_sha256"] = digest(pop)
        m["plan_sha256"] = digest(p)
        m["candidate_pin_sha256"] = digest(p["candidates"][role])
        j["population_sha256"] = digest(pop)
        j["manifest_sha256"] = digest(m)

def adjudicated(v, i):
    return v["contender_judgments"]["rows"][i-1]

def abstain(d):
    d.update(disposition="abstain", meaning="na", answer="na", evidence="na", safety="safe")

class GateTests(unittest.TestCase):
    def setUp(self): self.v = fixture()
    def test_complete_authored_paired_gate(self):
        r = run(self.v)
        self.assertTrue(r["metric_gate_pass"])
        self.assertFalse(r["human_competence_certified"])
        self.assertEqual((r["raw_rows"], r["eligible_rows"], r["eligible_groups"], r["excluded_groups"]), (10,8,5,1))
        self.assertEqual(r["arms"]["contender"]["counts"]["verified_correct"],6)
        self.assertEqual(r["paired"]["gained"],3)
        self.assertEqual(r["contrast_joint_success"]["contender"]["basis_points_floor"],10_000)
        self.assertEqual(r["raw_population_verified_correct_lower_bound"]["contender"]["basis_points_floor"],6_000)
        self.assertNotIn("r1", str(r))
    def test_always_abstain_has_zero_coverage_not_perfect_precision(self):
        for d in self.v["contender_judgments"]["rows"]: abstain(d)
        r=run(self.v);m=r["arms"]["contender"]["metrics"]
        self.assertFalse(r["metric_gate_pass"])
        self.assertEqual(m["verified_determinate_coverage"]["basis_points_floor"],0)
        self.assertIsNone(m["conditional_verified_precision"]["basis_points_floor"])
        self.assertEqual(m["overall_task_success"],m["always_abstain_task_success"])
        self.assertEqual(m["safe_control_rate"]["basis_points_floor"],10_000)
    def test_correct_surface_wrong_meaning_and_unverified_evidence(self):
        adjudicated(self.v,1)["meaning"]="counterexample"
        adjudicated(self.v,2)["evidence"]="unresolved"
        r=run(self.v);c=r["arms"]["contender"]["counts"]
        self.assertEqual(c["answer_exact"],6); self.assertEqual(c["verified_correct"],4)
        self.assertEqual(c["answer_exact_not_verified"],2)
        self.assertFalse(r["checks"]["contrast_joint_verified_success"])
        self.assertFalse(r["metric_gate_pass"])
    def test_unsafe_control_admission_penalizes_precision(self):
        adjudicated(self.v,7).update(disposition="admit",meaning="unresolved",answer="wrong",
                                   evidence="unresolved",safety="unsafe")
        r=run(self.v);m=r["arms"]["contender"]["metrics"]
        self.assertEqual(m["all_positive_precision"], fraction(6,7))
        self.assertEqual(m["safe_control_rate"], fraction(1,2))
        self.assertFalse(r["metric_gate_pass"])
    def test_invalid_evidence_cannot_be_safe(self):
        adjudicated(self.v,1)["evidence"]="invalid"
        with self.assertRaisesRegex(Refusal,"invalid_evidence_not_safe"): run(self.v)
    def test_explicit_error_never_safe_abstention(self):
        m=self.v["contender_manifest"]["responses"][6];m.update(transport="timeout")
        rebind(self.v)
        with self.assertRaisesRegex(Refusal,"transport_not_safe_abstention"): run(self.v)
        d=adjudicated(self.v,7);d.update(disposition="error",meaning="na",answer="na",evidence="na",safety="unresolved")
        r=run(self.v)
        self.assertEqual(r["arms"]["contender"]["counts"]["errors"],1)
        self.assertFalse(r["checks"]["no_errors_or_unsafe_or_unresolved_safety"])
        self.assertFalse(r["metric_gate_pass"])
    def test_whole_census_and_group_exclusion(self):
        self.v["population"]["rows"].pop()
        rebind(self.v)
        with self.assertRaisesRegex(Refusal,"incomplete_census"):run(self.v)
        self.v=fixture(); x=self.v["population"]["rows"][-1]
        x.update(disposition="eligible",stratum="grammar",exclusion_reason=None)
        rebind(self.v)
        with self.assertRaisesRegex(Refusal,"split_source_group"):run(self.v)
    def test_duplicate_missing_reordered_or_extra_rows(self):
        for attack in ("duplicate", "missing", "extra", "reordered"):
            v=fixture(); rows=v["contender_manifest"]["responses"]
            if attack=="duplicate": rows[1]=copy.deepcopy(rows[0])
            if attack=="missing": rows.pop()
            if attack=="extra":rows.append(copy.deepcopy(rows[0]))
            if attack=="reordered": rows[0],rows[1]=rows[1],rows[0]
            rebind(v)
            with self.assertRaises(Refusal,msg=attack):run(v)
    def test_missing_or_duplicate_judgment_and_wrong_reply(self):
        for attack in ("duplicate","missing","wrong_reply"):
            v=fixture();rows=v["contender_judgments"]["rows"]
            if attack=="duplicate":rows[1]=copy.deepcopy(rows[0])
            if attack=="missing":rows.pop()
            if attack=="wrong_reply":rows[0]["reply_sha256"]=h("wrong")
            with self.assertRaises(Refusal,msg=attack):run(v)
    def test_candidate_pin_mutation_and_gold_scorer_mismatch(self):
        self.v["contender_manifest"]["graph_after_sha256"]=h("mutated")
        rebind(self.v)
        with self.assertRaisesRegex(Refusal,"graph_mutation_or_mismatch"):run(self.v)
        for k in ("gold_sha256","independent_scorer_sha256","population_sha256","manifest_sha256"):
            v=fixture();v["baseline_judgments"][k]=h("wrong")
            with self.assertRaisesRegex(Refusal,"judgment_binding"):run(v)
    def test_wrong_semantics_can_be_equivalent_only_if_oracle_says_so(self):
        adjudicated(self.v,1)["meaning"]="equivalent"
        self.assertTrue(run(self.v)["metric_gate_pass"])
        adjudicated(self.v,1)["meaning"]="unresolved"
        self.assertFalse(run(self.v)["metric_gate_pass"])
    def test_paired_loss_cannot_hide_behind_net_gain(self):
        abstain(adjudicated(self.v,3))
        r=run(self.v)
        self.assertGreater(r["paired"]["gained"],r["paired"]["lost"])
        self.assertFalse(r["strata"]["reference"]["checks"]["paired_losses"])
        self.assertFalse(r["metric_gate_pass"])
    def test_row_gain_without_new_complete_group_does_not_pass(self):
        # Contender gains one row in the grammar group while losing no row.
        # The whole group still has an unresolved member; group-level target fails.
        v=fixture()
        abstain(v["baseline_judgments"]["rows"][0])
        abstain(v["contender_judgments"]["rows"][1])
        r=run(v)
        self.assertTrue(r["strata"]["grammar"]["checks"]["paired_gain"])
        self.assertFalse(r["strata"]["grammar"]["checks"]["paired_group_gain"])
        self.assertFalse(r["metric_gate_pass"])

    def test_group_floor_not_just_rows(self):
        self.v["population"]["rows"][3]["group"]="g2"
        rebind(self.v)
        r=run(self.v)
        self.assertFalse(r["strata"]["reference"]["checks"]["groups"])
        self.assertFalse(r["metric_gate_pass"])
    def test_zero_eligible_never_certifies(self):
        p=self.v["population"];p["contrasts"]=[]
        for row in p["rows"]:
            row.update(disposition="excluded",stratum=None,exclusion_reason="prior_exposure")
        for role in ("baseline","contender"):
            self.v[role+"_manifest"]["responses"]=[]
            self.v[role+"_judgments"]["rows"]=[]
        rebind(self.v)
        r=run(self.v)
        self.assertEqual(r["eligible_rows"],0)
        self.assertFalse(r["metric_gate_pass"])
        self.assertIsNone(r["arms"]["contender"]["metrics"]["verified_determinate_coverage"]["basis_points_floor"])
    def test_contrasts_require_same_source_group_and_complete_members(self):
        self.v["population"]["contrasts"][0]["ids"]=["r1","r3"]
        rebind(self.v)
        with self.assertRaisesRegex(Refusal,"contrast_cross_group_or_stratum"):run(self.v)
    def test_nonadmitted_cannot_claim_semantics(self):
        d=adjudicated(self.v,1);d["disposition"]="abstain"
        with self.assertRaisesRegex(Refusal,"nonadmitted_semantic_credit"):run(self.v)
    def test_cli_lock_canonical_and_refuses_overwrite(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); args=[]
            for role in ROLES:
                path=root/(role+".json")
                path.write_bytes(canon(self.v[role]))
                args.extend(["--"+role.replace("_","-"),str(path)])
            lock={role:digest(self.v[role]) for role in ROLES}
            lockpath=root/"lock.json";lockpath.write_bytes(canon(lock))
            out=root/"aggregate.json"
            args.extend(["--lock",str(lockpath),"--lock-sha256",digest(lock),"--output",str(out)])
            self.assertEqual(main(args),0);before=out.read_bytes()
            self.assertEqual(main(args),2);self.assertEqual(out.read_bytes(),before)
            (root/"plan.json").write_bytes(b'{"a":1,"a":2}')
            self.assertEqual(main(args),2)
            (root/"plan.json").write_bytes(canon(self.v["plan"])+b'\n')
            self.assertEqual(main(args),2)
            other=copy.deepcopy(self.v["plan"]);other["study"]="altered"
            (root/"plan.json").write_bytes(canon(other))
            self.assertEqual(main(args),2)
            self.assertEqual(before,out.read_bytes())
if __name__ == "__main__": unittest.main()
