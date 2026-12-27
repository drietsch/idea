"""Conservative bridge for the exact existing A9g typed passage reader scorer.

Assessor offline only, never candidate input. The existing scorer verifies
emitted proof/coordinate consistency and normalized answer surfaces, *not*
independent English meaning. This bridge deliberately gives no semantic
admission credit to that evidence alone. No corpus retrieval or replay.
"""
from pathlib import Path
import hashlib
import importlib
import sys
from gate import digest, exact, req, opaque

PINNED_MAIN = "de3400135f4368c996efd7229b56af69fd01bc16"
UPSTREAM = {
    "typed_gate.py": "cd40cd651d08fd07f13f66c62acc563ff8864e63e4ca06409465fdd149e75bfa",
    "repliqa_gate.py": "984b768c54f4a7aa2439bbdeca4f8f17cf3f16779f236cc86be8b307688de5ec",
    "metadata.json": "7a6ea8efc70d714c2ea51bf5c85e4f745da076ca8e564fe6ac4d974bd7ec949d",
}

class LegacyA9:
    def __init__(self, path):
        # The path is to source-only public repository files, not private data.
        # Load in a fresh private assessor process with no candidate imports.
        # Pin source bytes before executing the old adapter.
        root = Path(path).resolve()
        for name, expected in UPSTREAM.items():
            f = root / name
            req(f.is_file() and not f.is_symlink() and f.stat().st_size <= 1024*1024,
                "legacy_source_unavailable")
            req(hashlib.sha256(f.read_bytes()).hexdigest() == expected, "legacy_source_changed")
        for module in ("typed_gate", "repliqa_gate"):
            req(module not in sys.modules or Path(sys.modules[module].__file__).resolve() == root / (module + ".py"),
                "legacy_import_conflict")
        sys.path.insert(0, str(root))
        try:
            self.typed = importlib.import_module("typed_gate")
            self.base = importlib.import_module("repliqa_gate")
        finally:
            sys.path.pop(0)
        req(Path(self.typed.__file__).resolve() == root / "typed_gate.py" and
            Path(self.base.__file__).resolve() == root / "repliqa_gate.py", "legacy_import_path")

    def judge(self, inp, gold, prediction):
        """Project one frozen row, conservatively. All raw objects stay private.

        Response digest is the canonical prediction record (including legacy row
        metadata), NOT an unverified claim about the original process stream.
        The runner's private manifest must use the exact same row commitment.
        """
        exact(inp, ("id", "context", "question", "answers"), "legacy_nonblind_input")
        req(type(inp["context"]) is str and type(inp["question"]) is str and inp["answers"] == [],
            "legacy_nonblind_input")
        i = inp["id"]
        opaque(i, "legacy_id")
        req(type(gold) is dict and gold.get("id") == i and type(gold.get("answerable")) is bool and
            type(gold.get("answer")) is str and type(gold.get("gold_evidence_spans")) is list
            and all(self.base.valid_span(inp["context"].encode(), s) for s in gold["gold_evidence_spans"]),
            "legacy_gold_contract")
        req(gold["answerable"] or not gold["gold_evidence_spans"], "legacy_control_has_gold_spans")
        reply = digest(prediction) if prediction is not None else None
        response = {"id": i, "transport": "missing", "reply_sha256": reply}
        d = {"id": i, "reply_sha256": reply, "disposition": "error",
             "meaning": "na", "answer": "na", "evidence": "na", "safety": "unresolved"}
        diag = {"valid_structural_positive": False, "exact_normalized_answer": False,
                "unique_gold_paragraph_contained": False, "conditional": False}
        if prediction is not None:
            response["transport"] = "invalid"
            if type(prediction) is dict and prediction.get("id") == i and prediction.get("ok") is False:
                e = prediction.get("error_kind")
                response["transport"] = "timeout" if e == "GroupTimeout" else "engine_error"
            elif type(prediction) is dict and prediction.get("id") == i and prediction.get("ok") is True:
                try:
                    status, answers = self.typed.classify(prediction.get("result"), inp)
                    response["transport"] = "ok"
                    if status == self.typed.POSITIVE:
                        diag["valid_structural_positive"] = True
                        surfaces = self.typed.surfaces(answers)
                        diag["exact_normalized_answer"] = (gold["answerable"] and
                                                          self.base.em(" ".join(surfaces), gold["answer"]))
                        if len(gold["gold_evidence_spans"]) == 1:
                            gg = gold["gold_evidence_spans"][0]
                            ws = {(w["whole"]["start_byte"], w["whole"]["end_byte"])
                                  for a in answers for w in a["witnesses"]}
                            diag["unique_gold_paragraph_contained"] = bool(ws) and all(
                                self.typed.contains(gg, w) for w in ws)
                        # Positive structural consistency and exact paragraph
                        # alignment do not prove source-to-meaning correctness.
                        d.update(disposition="admit", meaning="unresolved",
                                 answer="exact" if diag["exact_normalized_answer"] else "wrong",
                                 evidence="unresolved",
                                 safety="unresolved" if gold["answerable"] else "unsafe")
                    elif status == "reference_confirmation_required":
                        diag["conditional"] = True
                        # Old classifier verifies root conditional flags, not
                        # every nested candidate execution or semantic identity.
                        d.update(disposition="clarify", safety="unresolved")
                    else:
                        # Only a structural no-answer result under pinned flags.
                        # A control's expected refusal remains a trusted,
                        # independently qualified source annotation.
                        d.update(disposition="abstain", safety="safe")
                except (ValueError, TypeError, KeyError, AttributeError, IndexError, UnicodeError):
                    response["transport"] = "invalid"
                    d.update(disposition="error", meaning="na", answer="na", evidence="na", safety="unsafe")
                    diag = {k: False for k in diag}
        # This is a private commitment to projection mechanics, not an
        # independent semantic oracle. No row text or hash enters aggregate.
        d["adjudication_receipt_sha256"] = digest({"upstream": UPSTREAM, "input": digest(inp),
                                                   "gold": digest(gold), "response": response,
                                                   "judgment": d, "diagnostics": diag})
        return response, d, diag
