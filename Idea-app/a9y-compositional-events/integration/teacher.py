#!/usr/bin/env python3
"""Independent authored A9y point-scene instrument and reference teacher.

The instrument exposes explicit positive/negative cell observations for exactly
three ticks, not complete intervals. The teacher receives only the raw utterance
and its scene; no candidate identity, inferred boundaries, operator, mask, or
result is provided. These are authored simulator labels, not human English or
external-world truth.
"""
from itertools import combinations_with_replacement
from pathlib import Path
import hashlib
import json

BASE = (
    "Did each moss token return to the yard?",
    "Did any moss token enter the yard?",
    "Did any moss token leave the yard?",
)
EXT = "Did no moss token return to the yard?"
HOLD = (
    "Did each silver tile enter the north bay?",
    "Did each silver tile leave the north bay?",
    "Did any silver tile return to the north bay?",
    "Did no silver tile enter the north bay?",
    "Did no silver tile leave the north bay?",
)
# Separate predeclared adversarial acquisition only, never main training or
# heldout population. One new source frame removes the shared-Q clue.
AMB_SOURCE = "Did no moss token leave the yard?"
AMB_EXT = "Did other moss token return to the yard?"
AMB_QUERY = "Did other silver tile enter the north bay?"
AMB_WITNESS = (12,)
AMB_SOURCE_ID = "a9y-ambiguity-source-no-leave"
AMB_INQUIRY = "a9y-ambiguity-factor"
SOURCE_IDS = tuple(f"a9x-actual-frame-{i}" for i in range(3))
TRAIN = tuple(w for n in (1, 2, 3) for w in combinations_with_replacement(range(16), n) if any(b & 8 for b in w))
TEST = tuple(w for w in combinations_with_replacement(range(16), 4) if any(b & 8 for b in w))
FIXED_INDICES = tuple((f, j) for f, indices in enumerate([
    [0, 4, 3531, 3545],
    [0, 2, 3476, 3545],
    [0, 5, 3540, 3545],
    [0, 4, 3540, 3545],
    [0, 2, 3510, 3545],
]) for j in indices)


def canonical(x):
    return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")


def digest(x):
    return hashlib.sha256(canonical(x)).hexdigest()


def teacher(raw, manifest, cells):
    """Match only the fixed utterance list; evaluate explicit observation cells."""
    if raw not in BASE + (EXT, AMB_SOURCE, AMB_EXT) + HOLD:
        return None
    if len(manifest["classes"]) != 1 or len(manifest["places"]) != 2 or len(manifest["times"]) != 3:
        return None
    expected_aliases = ("silver tile", "north bay") if raw in HOLD else ("moss token", "yard")
    known = {}
    for kind, name in zip(("class", "place"), expected_aliases):
        candidates = [x["id"] for x in manifest["aliases"] if x["kind"] == kind and x["text"] == name]
        if len(candidates) != 1:
            return None
        known[kind] = candidates[0]
    objects = manifest["objects"]
    if not 1 <= len(objects) <= 4 or len(set(objects)) != len(objects):
        return None
    klass, place = known["class"], known["place"]
    if klass not in manifest["classes"] or place not in manifest["places"]:
        return None
    truth = {}
    for cell in cells:
        event = cell["event"]
        if event["world"] != manifest["world"] or event["recipient"] is not None:
            return None
        key = (event["predicate"], event["agent"], event["theme"], event["time"])
        if key in truth:
            return None
        pair = cell["truth"], cell["extent"]
        if pair == ("Positive", "WitnessedOccurrence"):
            truth[key] = True
        elif pair == ("Negative", "FullNegativeCoverage"):
            truth[key] = False
        else:
            return None
    members = []
    observed_keys = set()
    for obj in objects:
        ck = ("a9x-class-member", obj, klass, "a9x-manifest")
        observed_keys.add(ck)
        if ck not in truth:
            return None
        occupancy = {}
        for site in manifest["places"]:
            row = []
            for time in manifest["times"]:
                k = ("a9x-occupancy", obj, site, time)
                observed_keys.add(k)
                if k not in truth:
                    return None
                row.append(truth[k])
            occupancy[site] = tuple(row)
        if any(sum(occupancy[site][t] for site in manifest["places"]) > 1 for t in range(3)):
            return None
        if truth[ck]:
            members.append(occupancy[place])
    if set(truth) != observed_keys or not members:
        return None
    enters = [last and not mid for old, mid, last in members]
    leaves = [mid and not last for old, mid, last in members]
    returns = [old and not mid and last for old, mid, last in members]
    # Explicit reference conditions, not tokenizer-driven operator selection.
    return {
        BASE[0]: all(returns),
        BASE[1]: any(enters),
        BASE[2]: any(leaves),
        EXT: not any(returns),
        AMB_SOURCE: not any(leaves),
        AMB_EXT: all(returns),
        HOLD[0]: all(enters),
        HOLD[1]: all(leaves),
        HOLD[2]: any(returns),
        HOLD[3]: not any(enters),
        HOLD[4]: not any(leaves),
    }[raw]


def scene(bits, identity, unseen=False):
    """Fresh identity per scene; both place occupancies explicitly witnessed."""
    objects = [f"{identity}-o{i}" for i in range(len(bits))]
    klass = "silver-class" if unseen else "moss-class"
    place = "north-site" if unseen else "yard-site"
    other = "other-site"
    manifest = {
        "world": identity, "objects": objects, "classes": [klass],
        "places": [place, other], "times": ["t0", "t1", "t2"],
        "aliases": [
            {"kind": "class", "id": klass, "text": "silver tile" if unseen else "moss token"},
            {"kind": "place", "id": place, "text": "north bay" if unseen else "yard"},
            {"kind": "place", "id": other, "text": "south bay" if unseen else "shed"},
        ],
    }
    cells = []

    def observe(obj, predicate, theme, time, value):
        cells.append({
            "event": {"world": identity, "predicate": predicate, "agent": obj,
                      "theme": theme, "time": time, "recipient": None},
            "truth": "Positive" if value else "Negative",
            "extent": "WitnessedOccurrence" if value else "FullNegativeCoverage",
        })

    for obj, sig in zip(objects, bits):
        observe(obj, "a9x-class-member", klass, "a9x-manifest", bool(sig & 8))
        for i, time in enumerate(manifest["times"]):
            at = bool(sig & (1 << i))
            observe(obj, "a9x-occupancy", place, time, at)
            observe(obj, "a9x-occupancy", other, time, not at)
    return {
        "source": identity + "-instrument",
        "attestation": "authored independent simulator point-scene measurement, not externally authenticated sensor",
        "manifest": manifest, "cells": cells,
    }


def label_signature(raw, world):
    s = scene(world, "oracle", unseen=raw in HOLD)
    return teacher(raw, s["manifest"], s["cells"])


def denominator_manifest():
    assert len(TRAIN) == 804 and len(TEST) == 3546 and set(TRAIN).isdisjoint(TEST)
    prospective = json.loads((Path(__file__).parent.parent / "AUTHORED-RESULTS.json").read_text())
    assert digest(TRAIN) == prospective["training_pool_sha256"], "training order differs"
    assert digest(TEST) == prospective["heldout_pool_sha256"], "heldout order differs"
    assert list(HOLD) == [r["raw"] for r in prospective["heldout_frames"]], "raw freeze differs"
    assert digest(FIXED_INDICES) == prospective["grounded_sample_design"]["digest"], "fixed indices digest differs"
    assert [list(x) for x in FIXED_INDICES] == prospective["grounded_sample_design"]["indices"], "fixed indices differ"
    balanced = []
    for frame_index, raw in enumerate(HOLD):
        labels = tuple(label_signature(raw, w) for w in TEST)
        assert all(type(y) is bool for y in labels)
        expected = prospective["heldout_frames"][frame_index]
        assert sum(labels) == expected["positive"] and len(labels) - sum(labels) == expected["negative"]
        # Teacher-only selection independently repeats the authored design. The
        # stored indices are immutable even if a future predictor disagrees.
        chosen = []
        for value in (False, True):
            indices = [i for i, y in enumerate(labels) if y is value]
            chosen.extend([indices[0], indices[-1]])
        assert tuple(sorted(chosen)) == tuple(j for f, j in FIXED_INDICES if f == frame_index)
        assert sum(labels[j] for f, j in FIXED_INDICES if f == frame_index) == 2
        balanced.append({"frame": frame_index, "positive": sum(labels), "negative": len(labels) - sum(labels),
                         "teacher_labels_sha256": digest(labels)})
    return {
        "schema": "a9y-independent-authored-gate-v1",
        "source_ids": SOURCE_IDS, "source_raw": BASE, "new_factor_raw": EXT, "heldout_raw": HOLD,
        "train_worlds_each": len(TRAIN), "test_worlds_each": len(TEST),
        "train_sha256": digest(TRAIN), "test_sha256": digest(TEST),
        "heldout_total": len(HOLD) * len(TEST), "fixed_actual_A8_indices": FIXED_INDICES,
        "fixed_indices_sha256": digest(FIXED_INDICES), "teacher_denominators": balanced,
        "simulator_only": True, "new_corpus": False, "independent_human_test": False,
        "separate_post_main_ambiguity_control": {
            "source": AMB_SOURCE, "extension": AMB_EXT, "query": AMB_QUERY,
            "source_id": AMB_SOURCE_ID, "inquiry_id": AMB_INQUIRY,
            "witness": AMB_WITNESS,
            "expected":"abstain_model_disagreement",
            "selection":"fixed distinguishing signature; no predictor-selected case",
            "reason":"both assignments of the two residual spans to typed roles survive source evidence",
        },
    }


if __name__ == "__main__":
    print(json.dumps(denominator_manifest(), sort_keys=True, indent=2))
