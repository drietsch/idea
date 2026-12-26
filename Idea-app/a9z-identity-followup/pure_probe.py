#!/usr/bin/env python3
"""Exercise actual staged Rust evidence/core entry points, not canonical Store."""
import argparse
import json
from pathlib import Path
import subprocess
from fixture import cases, expect, preflight
from teacher import canonical
from instrument import project_independent, directed_member


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("pure_binary", type=Path)
    args = parser.parse_args()
    design = preflight()
    inputs, phases = [], list(cases())
    for case in phases:
        r = case["recipe"]
        inputs.append({"id": r.identity, "view": r.expected_view(),
                       "class": r.manifest["classes"][0], "place": r.inside, "interval": r.scope,
                       "artifacts": {h: {"kind": "IdeaEvidenceArtifact", "value": {"payload": p, "digest": h},
                                         "links": {"LEDGER": "evidence:" + r.identity}}
                                     for h, p in r.payloads.items()}})
    run = subprocess.run([str(args.pure_binary.resolve())],
                         input=b"".join(canonical(q) + b"\n" for q in inputs), capture_output=True, check=True)
    results = [json.loads(line) for line in run.stdout.splitlines()]
    expect(len(results) == len(phases), "pure probe omitted fixture")
    count = 0
    for case, reply in zip(phases, results):
        expect(reply["ok"] is case["valid_projection"], f"pure projector refusal mismatch {case['name']}")
        if reply["ok"]:
            r = case["recipe"]
            scene = project_independent(r)
            expect(reply["scene"] == scene, "pure Rust vs independent exact projected scene differs")
            rows = {m["object_id"]: m for m in reply["members"]}
            expect(set(rows) == set(case["role_map"].values()), "pure probe dropped/duplicated stable object")
            for role, obj in case["role_map"].items():
                label, ws, cov = directed_member(scene, obj, ("away", "toward"), r.inside, r.scope)
                m = rows[obj]
                expect(m["member"] is True and label is m["answer"] is case["expected_roles"][role], "pure member label differs")
                if label is True:
                    expect(m["witness_ids"] == ws and m["coverage_id"] is None, "pure positive stable-pair proof differs")
                elif label is False:
                    expect(m["coverage_id"] == cov and not m["witness_ids"], "pure negative scope proof differs")
                else:
                    expect(m["coverage_id"] is None and not m["witness_ids"], "pure unknown claims coverage")
                count += 1
            expect([q["answer"] for q in reply["quantifiers"]] == case["expected_answers"], "pure count completion differs")
    print(json.dumps({"schema":"a9z-post-gate-identity-pure-preflight-v1","actual_store":False,"simulator_only":True,
                      "pure_staged_evidence_core":True,"fixture_phases":len(phases),"valid_projection_member_proofs":count,
                      "pure_quantifier_completions":sum(3 for x in phases if x["valid_projection"]),
                      "stale_certificate_refused":True,"authored_reference_queries":design["query_denominator"]},indent=2))


if __name__ == "__main__":
    main()
