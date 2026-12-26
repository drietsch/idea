#!/usr/bin/env python3
"""Replay the separate actual regression RPC sequence without opening any Store.

Checks logged exact evidence mutations, phase projections, all explicit
member/window identity support proofs and exact cold/revision receipts.
No inference from main or followup summary alone.
"""
import argparse
import json
from pathlib import Path
from fixture import cases, expect, freeze_design, HOLD, raw_witness_identity
from teacher import canonical, sha
from instrument import compare_actual_scene
from actual_followup import verify_matched_scene, verify_member_support
from actual_store import INQUIRY
from audit import raw_receipt_hash


class Replay:
    def __init__(self, path):
        self.rows = iter(path.open())
        self.count = 0

    def request(self, op, fields, ok=True):
        line = next(self.rows, None)
        expect(line is not None, f"missing actual RPC {op}")
        row = json.loads(line)
        expect(row["sequence"] == self.count, "RPC sequence gap")
        self.count += 1
        expect(row["request"] == {"op": op, **fields}, f"actual request differs {op}")
        response = row["response"]
        expect(response["ok"] is ok, f"actual response status differs {op}")
        return response.get("result") if ok else response.get("error")

    def finished(self):
        expect(next(self.rows, None) is None, "additional unaccounted actual RPC")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    out = args.out
    frozen = json.loads((out / "FROZEN-SEPARATE-DESIGN.json").read_text())
    expect(canonical(frozen) == canonical(freeze_design()), "separate design/source mismatch")
    recorded_policy = json.loads((out / "EXACT-REUSED-ACTIVE-POLICY.json").read_text())
    replay = Replay(out / "actual/RPC-RECORDS.jsonl")
    status = replay.request("a9z-status", {"id": INQUIRY})
    expect(status == recorded_policy and status["status"] == "active_conditional_behavior", "reused actual policy not exact")
    covered = []
    history = {}
    cold_checked = stale_checked = member_rows = query_count = 0
    for case in cases():
        r = case["recipe"]
        old = history.get(r.identity)
        if old is None:
            v = replay.request("a9z-evidence-ingest", {"ledger": r.identity, "mutations": r.mutations})
        else:
            expect(old["witnesses"] == raw_witness_identity(r), "stable raw transition witnesses changed")
            delta = r.mutations[old["mutation_count"]:]
            if len(delta) == 1 and delta[0]["op"] == "correct":
                v = replay.request("evidence-apply", {"id": r.identity, "mutation": delta[0]})
            else:
                v = replay.request("a9z-evidence-ingest", {"ledger": r.identity, "mutations": delta})
        r.compare_actual_view(v)
        projection = replay.request("a9z-scene", {"ledger": r.identity, "world": r.identity}, ok=case["valid_projection"])
        if case["valid_projection"]:
            scene = compare_actual_scene(r, projection)
            verify_matched_scene(scene, case)
        else:
            scene = None
        if old:
            for raw, prior in zip(HOLD, old["receipts"]):
                replay.request("a9z-verify", {"id": INQUIRY, "ledger": r.identity, "world": r.identity,
                                             "raw": raw, "receipt": prior}, ok=False)
                stale_checked += 1
        receipts = []
        for raw, expected in zip(HOLD, case["expected_answers"]):
            fields = {"id": INQUIRY, "ledger": r.identity, "world": r.identity, "raw": raw}
            actual = replay.request("a9z-apply", fields)
            expect(raw_receipt_hash(actual) == actual["receipt_sha256"] and actual["answer"] is expected, "actual query receipt/answer differs")
            if scene is not None:
                proofs = verify_member_support(actual, case, scene, status)
                member_rows += len(proofs)
            else:
                expect(actual["status"].startswith("abstain_unverified"), "stale scope retained authority")
            receipts.append(actual)
            query_count += 1
        for raw, hot in zip(HOLD, receipts):
            fields = {"id": INQUIRY, "ledger": r.identity, "world": r.identity, "raw": raw}
            cold = replay.request("a9z-apply", fields)
            expect(cold == hot, "actual cold receipt differs")
            verified = replay.request("a9z-verify", {**fields, "receipt": hot})
            expect(verified["receipt_sha256"] == hot["receipt_sha256"], "actual cold verify receipt differs")
            cold_checked += 1
        covered.append({"phase": case["name"], "answer": [r["answer"] for r in receipts], "cold_exact": len(receipts)})
        history[r.identity] = {"mutation_count": len(r.mutations), "receipts": receipts, "witnesses": raw_witness_identity(r)}
    expect(replay.request("a9z-status", {"id": INQUIRY}) == status, "prior actual policy revised")
    replay.finished()
    expect(query_count == cold_checked == 24 and stale_checked == 12 and len(history) == 4, "actual replay denominator incomplete")
    print(json.dumps({"schema": "a9z-post-gate-identity-independent-log-replay-v1", "actual_store_logs": True,
                      "simulator_only": True, "separate_authored": True, "queries_exact": query_count,
                      "cold_exact": cold_checked, "stale_receipt_refusals": stale_checked,
                      "member_model_proof_rows":member_rows,"actual_fresh_ledgers":len(history),
                      "rpc_records": replay.count, "prior_active_policy_exact": True,"phases":covered},indent=2))


if __name__ == "__main__":
    main()
