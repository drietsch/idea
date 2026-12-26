#!/usr/bin/env python3
"""Independent authored A9z reference teacher and frozen denominator audit.

The teacher accepts raw utterance, complete declared discrete simulator
trajectories and requested (a,b] endpoints. It never accepts a learner
program/candidate identity, observed subset, or prediction. The generated
label and separately generated A8 observation stream share only simulator
ground truth. No human-language or continuous-time authority.
"""
from functools import lru_cache
import hashlib
from itertools import combinations_with_replacement
import json
from pathlib import Path

NEW = "Did any moss token leave and return to the yard during the window?"
HOLD = (
    "Did each silver tile leave and return to the north bay during the watch?",
    "Did any silver tile leave and return to the north bay during the watch?",
    "Did no silver tile leave and return to the north bay during the watch?",
)
WINDOWS = ((0, 4), (1, 3))
TRAIN_WINDOW = (0, 3)
TRAIN_N = 5576
HOLD_N = 714120
FIXED_INDICES = {
    ((0, 4), 0): {"False": (0, 714119), "True": (5, 714105)},
    ((0, 4), 1): {"False": (0, 714119), "True": (5, 714114)},
    ((0, 4), 2): {"False": (5, 714114), "True": (0, 714119)},
    ((1, 3), 0): {"False": (0, 714119), "True": (10, 714050)},
    ((1, 3), 1): {"False": (0, 714119), "True": (10, 714084)},
    ((1, 3), 2): {"False": (10, 714084), "True": (0, 714119)},
}


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")


def sha(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def worlds(length, sizes):
    """Independent deterministic lexicographic combinations; no materialized large pool."""
    if (length, tuple(sizes)) not in ((4, (1, 2, 3)), (5, (4,))):
        raise ValueError("outside frozen typed signature denominator")
    member = 1 << length
    for n in sizes:
        for w in combinations_with_replacement(range(member * 2), n):
            if any(x & member for x in w):
                yield w


def trace(bits, length):
    return tuple(bool(bits & (1 << t)) for t in range(length))


def trajectories(signature, length):
    """Complete independent simulator trajectories, not a witness or artifact."""
    member = 1 << length
    if not 1 <= len(signature) <= 4 or any(type(x) is not int or not 0 <= x < (member << 1) for x in signature):
        raise ValueError("outside signature domain")
    return tuple({"member": bool(x & member), "states": trace(x, length)} for x in signature)


def person_excursion(states, a, b):
    """Explicit exit then subsequent entry; point occupancy alone is insufficient."""
    if not 0 <= a < b < len(states) or any(type(x) is not bool for x in states):
        raise ValueError("invalid complete simulator trajectory")
    departed = False
    for t in range(a + 1, b + 1):
        old, new = states[t - 1], states[t]
        if old and not new:
            departed = True
        if departed and not old and new:
            return True
    return False


def teacher(raw, people, a, b):
    if raw not in (NEW,) + HOLD:
        return None
    if not 1 <= len(people) <= 4 or any(type(p.get("member")) is not bool for p in people):
        return None
    members = [p for p in people if p["member"]]
    if not members:
        return None
    try:
        labels = [person_excursion(p["states"], a, b) for p in members]
    except (ValueError, KeyError, TypeError):
        return None
    if raw == NEW or raw == HOLD[1]:
        return any(labels)
    if raw == HOLD[0]:
        return all(labels)
    return not any(labels)


@lru_cache(maxsize=256)
def _teacher_object(bits, length, a, b):
    return person_excursion(trace(bits, length), a, b)


def signature_label(raw, signature, length, a, b):
    """Memory-bounded teacher lookup for the complete finite authored pool."""
    member = 1 << length
    if not 1 <= len(signature) <= 4 or any(type(x) is not int or not 0 <= x < (member << 1) for x in signature):
        return None
    labels = [_teacher_object(x & (member - 1), length, a, b) for x in signature if x & member]
    if not labels:
        return None
    # Compare against full-trajectory teacher on every actual observation and
    # all training worlds; this efficient branch only serves finite pools.
    if raw == NEW or raw == HOLD[1]:
        return any(labels)
    if raw == HOLD[0]:
        return all(labels)
    if raw == HOLD[2]:
        return not any(labels)
    return None


def pool_digest(pool):
    """Hash canonical ordered JSON list without retaining the whole test pool."""
    h, count = hashlib.sha256(b"["), 0
    for w in pool:
        if count:
            h.update(b",")
        h.update(canonical(w))
        count += 1
    h.update(b"]")
    return count, h.hexdigest()


def sample_worlds():
    """Frozen teacher sample indices only. Exact order is predetermined."""
    selected = {}
    needed = {x for group in FIXED_INDICES.values() for pair in group.values() for x in pair}
    for i, world in enumerate(worlds(5, (4,))):
        if i in needed:
            selected[i] = world
    assert set(selected) == needed
    rows = []
    for window in WINDOWS:
        for f, raw in enumerate(HOLD):
            for expected, indices in FIXED_INDICES[window, f].items():
                for index in indices:
                    w = selected[index]
                    label = teacher(raw, trajectories(w, 5), *window)
                    assert label is (expected == "True")
                    rows.append({"interval": window, "frame": f, "index": index,
                                 "world": w, "teacher_label": label})
    assert len(rows) == 24 and sum(x["teacher_label"] for x in rows) == 12
    return rows


def denominator_manifest(full=True):
    """Exact immutable denominator/stratification; full mode also recomputes
    all six authored outcome digests as (signature, teacher_label, same label).
    No prediction or actual observation is exposed to the learner here.
    """
    authored = json.loads((Path(__file__).resolve().parents[2] / "a9z-interval-events/AUTHORED-RESULTS.json").read_text())
    train = tuple(worlds(4, (1, 2, 3)))
    assert len(train) == TRAIN_N == authored["training_denominator"]
    assert sha(train) == authored["training_pool_digest"]
    assert all(teacher(NEW, trajectories(w, 4), *TRAIN_WINDOW) == signature_label(NEW, w, 4, *TRAIN_WINDOW) for w in train)
    rows = sample_worlds()
    hold_count, hold_digest = pool_digest(worlds(5, (4,)))
    assert hold_count == HOLD_N
    groups = []
    for group_index, a in enumerate(authored["heldout"]):
        window = tuple(a["interval"])
        f = HOLD.index(a["raw"])
        assert group_index == WINDOWS.index(window) * 3 + f
        expected = FIXED_INDICES[window, f]
        assert a["sample_indices"] == {k: list(v) for k, v in expected.items()}, "authored indices differ"
        assert a["denominator"] == HOLD_N
        groups.append({"interval": window, "frame": f, "raw": HOLD[f], "denominator": HOLD_N,
                       "expected_positive": a["positive"], "expected_negative": a["negative"],
                       "authored_expected_answer_digest": a["digest"],
                       "sample_indices": expected})
    if full:
        for window in WINDOWS:
            seq = [g for g in groups if g["interval"] == window]
            hashes = [hashlib.sha256() for _ in seq]
            pos = [0] * len(seq)
            indices = [{False: [], True: []} for _ in seq]
            for i, w in enumerate(worlds(5, (4,))):
                for f, raw in enumerate(HOLD):
                    y = signature_label(raw, w, 5, *window)
                    assert type(y) is bool
                    hashes[f].update(canonical((w, y, y)) + b"\n")
                    pos[f] += y
                    ids = indices[f][y]
                    if len(ids) < 2:
                        ids.append(i)
                    else:
                        ids[-1] = i
            for f, group in enumerate(seq):
                assert hashes[f].hexdigest() == group["authored_expected_answer_digest"], "full independent teacher digest differs"
                assert pos[f] == group["expected_positive"]
                assert HOLD_N - pos[f] == group["expected_negative"]
                assert {str(k): tuple(v) for k, v in indices[f].items()} == group["sample_indices"], "teacher stratification differs"
    return {"schema": "a9z-independent-authored-gate-v1",
            "train_raw": NEW, "train_interval": TRAIN_WINDOW,
            "train_length": 4, "train_denominator": TRAIN_N, "train_sha256": sha(train),
            "initial_grounding_signature": (21,), "initial_raw_candidate_disagreement_expected": True,
            "heldout_length": 5, "heldout_pool_per_group": HOLD_N, "heldout_pool_sha256": hold_digest,
            "heldout_total": len(groups) * HOLD_N, "groups": groups,
            "fixed_actual_samples": rows, "fixed_actual_samples_sha256": sha(rows),
            "full_teacher_denominator_replayed": full, "typed_only": True, "simulator_only": True,
            "new_corpus": False, "independent_human_test": False}


if __name__ == "__main__":
    import argparse
    p = argparse.ArgumentParser()
    p.add_argument("--fast", action="store_true", help="skip full streaming teacher digest replay; still verify all fixed sample indices")
    a = p.parse_args()
    print(json.dumps(denominator_manifest(not a.fast), indent=2, sort_keys=True))
