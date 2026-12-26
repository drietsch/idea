#!/usr/bin/env python3
"""Independent raw model enumeration, proof-table execution and stream audit."""
from functools import lru_cache
import hashlib
from itertools import product, combinations
import re
from teacher import canonical, sha, worlds, signature_label, TRAIN_WINDOW
from instrument import sha_struct, directed_member

PROGRAMS = ((["away"]), (["toward"]), (["away", "away"]), (["away", "toward"]),
            (["toward", "away"]), (["toward", "toward"]))


def replay_prior_source(pin, operator_inventory, status):
    """Reuse the independently validated A9y checker, not its learner.
    Reconstruct all earlier A9x versions, raw structural products, extension
    inventory and A9y active survivor identities from actual source pins.
    """
    import importlib.util
    from pathlib import Path
    p = Path(__file__).resolve().parents[2] / "a9y-audit-remediation/postaudit.py"
    spec = importlib.util.spec_from_file_location("a9y_prior_independent_audit", p)
    previous = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(previous)
    tables, exclusions = previous.check_inventory(operator_inventory)
    ops = operator_inventory["operators"]
    assert pin["operators"] == ops and pin["operator_inventory_sha256"] == operator_inventory["inventory_sha256"]
    assert pin["source_pin_sha256"] == sha(pin["source_pins"])
    assert pin["dependency_record_generation_sha256"] == operator_inventory["dependency_record_generation_sha256"]
    assert status["status"] == "active_conditional_behavior" and status["source_pins"] == pin["source_pins"]
    assert status["operators"] == ops and status["root_sha256"] == pin["root_sha256"]
    assert status["history_sha256"] == pin["history_sha256"]
    assert status["activation"]["version"] == pin["activation_version"] and status["learning"]["alive"] == pin["alive"]
    assert status["raw"] == pin["raw"] and status["frame"] == pin["frame"]
    prior = [previous.prior_pin_replay(source, ops, tables) for source in pin["source_pins"]]
    structures, models = previous.structural(pin["source_pins"], tables)
    regions = previous.split_frame(pin["frame"])
    extension = previous.extension(models, regions, tables)
    assert extension is not None
    assert [previous.wire_alt(x) for x in status["structural"]["alternatives"]] == structures
    assert [previous.wire_model(x) for x in status["structural"]["models"]] == models
    assert [previous.wire_extension(x) for x in status["extension"]] == extension
    vs = previous.VersionSpace(extension, regions, tables)
    for h in pin["history"]:
        assert h["raw"] == pin["raw"] and tuple(h["world_signature"]) == previous.TRAIN[h["index"]]
        assert previous.teacher(h["raw"], previous.TRAIN[h["index"]]) == h["label"]
        vs.add(h["index"], h["label"], h["teacher_id"], h["supersedes"], challenge=h["challenge"])
    alive, nxt, groups, grouped = vs.reconstruct()
    assert nxt is None and len(groups) == 1 and set(grouped.values()) >= {True, False}
    assert [previous.wire_extension(x) for x in pin["alive"]] == alive
    assert pin["models"] == [x["model"] for x in pin["alive"]]
    return {"proof_linked_operators": len(ops), "exclusions": exclusions,
            "prior_point_frames": prior, "structural_product": len(structures),
            "structural_retained": len(models), "extension_raw": len(extension),
            "extension_survivors": len(alive), "prior_A9y_active_measurements": len(pin["history"])}


def _tokens(raw):
    """The authored raw frames/aliases are ASCII, with exact UTF-8 byte spans."""
    out = []
    for m in re.finditer(r"\w+|[^\w\s]", raw, flags=re.UNICODE):
        start, end = m.span()
        out.append((m.group(), [len(raw[:start].encode()), len(raw[:end].encode())]))
    return out


def binding_inventory(raw, scene):
    toks = _tokens(raw)
    if not toks or len(toks) > 16:
        return None
    mf = scene["manifest"]
    root = scene["evidence"][0]
    hits = []
    endpoints = {i["id"]: [i["start"], i["end"]] for i in mf["intervals"]}
    for index, anchor in enumerate(mf["aliases"]):
        alias = {"phrase": anchor["text"], "kind": anchor["kind"], "identity": anchor["id"],
                 "evidence_id": sha_struct([scene["ledger"], scene["revision_digest"], root, index, anchor]),
                 "endpoints": endpoints.get(anchor["id"])}
        words = [x[0] for x in _tokens(anchor["text"])]
        for i in range(len(toks) - len(words) + 1):
            j = i + len(words)
            if [x[0] for x in toks[i:j]] == words:
                hits.append({"alias": alias, "token_span": [i, j], "byte_span": [toks[i][1][0], toks[j - 1][1][1]]})
    kind_order = {"class": 0, "place": 1, "interval": 2}
    hits.sort(key=lambda h: (h["alias"]["phrase"], kind_order[h["alias"]["kind"]], h["alias"]["identity"],
                             h["alias"]["evidence_id"], h["alias"]["endpoints"] or [], h["token_span"], h["byte_span"]))
    bindings = []
    groups = [[h for h in hits if h["alias"]["kind"] == k] for k in ("class", "place", "interval")]
    for c, p, i in product(*groups):
        if not (c["token_span"][1] <= p["token_span"][0] and p["token_span"][1] <= i["token_span"][0]):
            continue
        if len({c["alias"]["identity"], p["alias"]["identity"], i["alias"]["identity"]}) != 3:
            continue
        raw_tokens = [x[0] for x in toks]
        left = raw_tokens[:c["token_span"][0]]
        middle = raw_tokens[c["token_span"][1]:p["token_span"][0]]
        suffix = raw_tokens[p["token_span"][1]:i["token_span"][0]]
        tail = raw_tokens[i["token_span"][1]:]
        if not left or not middle or suffix != ["during", "the"] or tail != ["?"]:
            continue
        bindings.append({"before_class": left, "between_class_place": middle, "tail": tail,
                         "class_id": c["alias"]["identity"], "place_id": p["alias"]["identity"],
                         "interval_id": i["alias"]["identity"], "endpoints": i["alias"]["endpoints"],
                         "class_alias": c["alias"], "place_alias": p["alias"], "interval_alias": i["alias"]})
    refusal = "ambiguous_missing_or_extra_alias_cover" if len(hits) != 3 or len(bindings) != 1 else None
    return {"hits": hits, "bindings": bindings, "refusal": refusal}


def split_factor(seq, prefix, suffix):
    if len(seq) <= len(prefix) + len(suffix) or seq[:len(prefix)] != prefix or (suffix and seq[-len(suffix):] != suffix):
        return None
    return seq[len(prefix):len(seq) - len(suffix) if suffix else len(seq)]


def phrases(model, frame):
    shape = model["shape"]
    if shape["swap"] or shape["tail"] != frame["tail"]:
        return None
    q = split_factor(frame["before_class"], shape["prefix0"], shape["suffix0"])
    t = split_factor(frame["between_class_place"], shape["prefix1"], shape["suffix1"])
    return (q, t) if q is not None and t is not None else None


def map_factor(pairs, key):
    return next((value for phrase, value in pairs if phrase == key), None)


def hypotheses(models, frame, operators):
    """Exhaustive six raw interval ASTs per authenticated structural source model."""
    ids = {x["id"] for x in operators}
    out = []
    for i, m in enumerate(models):
        decoded = phrases(m, frame)
        assert decoded is not None, "source model unsupported (do not skip)"
        q, t = decoded
        op = map_factor(m["q"], q)
        assert op in ids and map_factor(m["t"], t) is None, "factor inventory not fully compatible"
        for p in PROGRAMS:
            out.append({"source_model_index": i, "training_operator_id": op, "interval_phrase": t, "program": {"steps": p}})
    assert 0 < len(out) <= 4096
    return out


def interpretations(models, alive, frame, operators):
    op = {o["id"]: o["evidence_id"] for o in operators}
    out = []
    for h in alive:
        i = {"hypothesis": h, "q_phrase": None, "t_phrase": None, "operator_id": None,
             "operator_evidence_id": None, "refusal": None}
        decoded = phrases(models[h["source_model_index"]], frame)
        if decoded is None:
            i["refusal"] = "literal_scaffold_mismatch"
        else:
            q, t = decoded
            i["q_phrase"], i["t_phrase"] = q, t
            qid = map_factor(models[h["source_model_index"]]["q"], q)
            if t != h["interval_phrase"]:
                i["refusal"] = "unknown_interval_factor"
            elif qid is None:
                i["refusal"] = "unknown_count_factor"
            else:
                i["operator_id"], i["operator_evidence_id"] = qid, op[qid]
        out.append(i)
    return out


@lru_cache(maxsize=256)
def object_pred(steps, bits, a, b):
    # Enumerate ordered index combinations, independent of teacher phrase
    # condition and of the core's scan-advancement implementation.
    directed = []
    for t in range(a + 1, b + 1):
        previous, current = bool(bits & (1 << (t - 1))), bool(bits & (1 << t))
        if previous != current:
            directed.append("toward" if current else "away")
    return any(tuple(x) == steps for x in combinations(directed, len(steps)))


def predict_signature(table, steps, signature, length, a, b):
    member = 1 << length
    members = [x for x in signature if x & member]
    if not 1 <= len(members) <= 4 or len(signature) > 4:
        return None
    n = sum(object_pred(tuple(steps), x & (member - 1), a, b) for x in members)
    return table[sum(i + 1 for i in range(1, len(members))) + n]


def completion(table, values):
    r = len(values)
    n = sum(x is True for x in values)
    u = sum(x is None for x in values)
    counts = list(range(n, n + u + 1)) if r else []
    answers = [table[sum(i + 1 for i in range(1, r)) + count] for count in counts]
    answer = answers[0] if answers and all(x == answers[0] for x in answers) else None
    return {"restrictor": r, "known_true": n, "unknown": u, "possible_counts": counts,
            "outcomes": answers, "answer": answer}


def scope_objects(scene, binding):
    a, b = binding["endpoints"]
    place = scene["manifest"]["places"].index(binding["place_id"])
    cls = scene["membership"][binding["class_id"]]
    result = []
    for obj in scene["manifest"]["objects"]:
        value = scene["objects"][obj]
        witnesses = [{"id": w["record"]["id"], "record_id": w["record"]["record_id"],
                      "time": w["time"], "toward": int(w["to"]) == place}
                     for w in value["witnesses"] if a < w["time"] <= b]
        c = next((x for x in value["certificates"] if x["interval"] == binding["interval_id"]), None)
        coverage = None if c is None else {"id": c["record"]["id"], "record_id": c["record"]["record_id"],
                                          "start": a, "end": b, "witness_ids": [w["id"] for w in witnesses]}
        result.append({"object_id": obj, "member": cls[obj], "witnesses": witnesses, "coverage": coverage})
    pins = [scene["ledger"], scene["manifest"]["world"], scene["revision"], scene["revision_digest"], scene["scene_digest"],
            binding["class_id"], binding["place_id"], binding["interval_id"], binding["endpoints"], result]
    return {"scope_pin": sha_struct(pins), "class_id": binding["class_id"], "place_id": binding["place_id"],
            "interval_id": binding["interval_id"], "start": a, "end": b, "objects": result}


def scope_evaluation(scene, binding, models, alive, ops):
    table = {o["id"]: o["table"] for o in ops}
    scope = scope_objects(scene, binding)
    rows = []
    for i in interpretations(models, alive, binding, ops):
        members = []
        c = None
        if i["operator_id"] is not None:
            for o in scope["objects"]:
                if not o["member"]:
                    continue
                label, ws, cov = directed_member(scene, o["object_id"], i["hypothesis"]["program"]["steps"],
                                                 binding["place_id"], binding["interval_id"])
                members.append({"object_id": o["object_id"], "value": label, "supporting_witnesses": ws,
                                "supporting_coverage": cov})
            c = completion(table[i["operator_id"]], [m["value"] for m in members])
        rows.append({"interpretation": i, "members": members, "completion": c, "answer": c["answer"] if c is not None else None})
    answers = {x["answer"] for x in rows}
    return {"scope_pin": scope["scope_pin"], "interpretation_evaluations": rows,
            "answer": next(iter(answers)) if len(answers) == 1 else None}


def _value(value):
    """serde_json::Value canonical key order (distinct from typed struct order)."""
    return json.loads(canonical(value))


def _ordered(x, keys):
    assert set(x) == set(keys)
    return {k: x[k] for k in keys}


def typed_operator(x):
    return _ordered(x, ("id", "evidence_id", "table"))


def typed_candidate(x):
    return _ordered(x, ("mask", "operator_id"))


def typed_model(x):
    m = _ordered(x, ("shape", "q", "t", "source_raw_candidates"))
    m["shape"] = _ordered(m["shape"], ("prefix0", "suffix0", "prefix1", "suffix1", "tail", "swap"))
    m["source_raw_candidates"] = [typed_candidate(c) for c in m["source_raw_candidates"]]
    return m


def typed_alias(x):
    return _ordered(x, ("phrase", "kind", "identity", "evidence_id", "endpoints"))


def typed_frame(x):
    b = _ordered(x, ("before_class", "between_class_place", "tail", "class_id", "place_id", "interval_id",
                     "endpoints", "class_alias", "place_alias", "interval_alias"))
    for k in ("class_alias", "place_alias", "interval_alias"):
        b[k] = typed_alias(b[k])
    return b


def typed_bindings(x):
    inv = _ordered(x, ("hits", "bindings", "refusal"))
    inv["hits"] = [{"alias": typed_alias(h["alias"]), "token_span": h["token_span"], "byte_span": h["byte_span"]} for h in inv["hits"]]
    inv["bindings"] = [typed_frame(b) for b in inv["bindings"]]
    return inv


def typed_scope(x):
    s = _ordered(x, ("scope_pin", "class_id", "place_id", "interval_id", "start", "end", "objects"))
    s["objects"] = []
    for o in x["objects"]:
        c = _ordered(o, ("object_id", "member", "witnesses", "coverage"))
        c["witnesses"] = [_ordered(w, ("id", "record_id", "time", "toward")) for w in c["witnesses"]]
        if c["coverage"] is not None:
            c["coverage"] = _ordered(c["coverage"], ("id", "record_id", "start", "end", "witness_ids"))
        s["objects"].append(c)
    return s


def typed_scene_pin(x):
    s = _ordered(x, ("ledger", "world", "revision", "revision_digest", "scene_digest", "projected"))
    s["projected"] = _value(s["projected"])
    return s


def typed_hypothesis(x):
    h = _ordered(x, ("source_model_index", "training_operator_id", "interval_phrase", "program"))
    h["program"] = _ordered(h["program"], ("steps",))
    return h


def typed_entry(x):
    e = _ordered(x, ("request", "scene", "binding_inventory", "binding", "scope", "world_signature", "index", "challenge", "prior_learning_sha256"))
    r = _ordered(e["request"], ("ledger", "world", "raw", "label", "teacher", "supersedes"))
    r["teacher"] = _ordered(r["teacher"], ("id", "payload", "sha256"))
    e["request"] = r
    e["scene"] = typed_scene_pin(e["scene"])
    e["binding_inventory"] = typed_bindings(e["binding_inventory"])
    e["binding"] = typed_frame(e["binding"])
    e["scope"] = typed_scope(e["scope"])
    return e


def verify_state_hashes(state):
    """Independently reconstruct root, full measurement history and proof-list
    SHA commitments from explicitly typed field order and canonical Value
    sub-objects. No merely matching copied digest fields accepted.
    """
    typed_root = {
        "source_id": state["source_pin"]["id"], "source_pin": _value(state["source_pin"]),
        "models": [typed_model(m) for m in state["source_models"]],
        "operators": [typed_operator(o) for o in state["operators"]],
        "raw": state["raw"], "scene": typed_scene_pin(state["root_scene"]),
        "binding_inventory": typed_bindings(state["root_binding_inventory"]),
        "binding": typed_frame(state["binding"]), "scope": typed_scope(state["root_scope"]),
        "initial_signature": state["initial_signature"], "hypotheses": [typed_hypothesis(h) for h in state["hypotheses"]],
        "pool_sha256": state["training_pool_sha256"],
    }
    assert sha_struct(typed_root) == state["root_sha256"], "typed interval root digest differs"
    assert sha_struct([typed_entry(e) for e in state["events"]]) == state["history_sha256"], "typed interval history digest differs"
    if state["activation"] is not None:
        a = state["activation"]
        assert a["root_sha256"] == state["root_sha256"] and a["history_sha256"] == state["history_sha256"]
        assert a["operator_sha256"] == sha_struct(typed_root["operators"]) and a["through_events"] == len(state["events"])
        assert a["learning"] == state["learning"]


def raw_receipt_hash(receipt):
    return sha({k: v for k, v in receipt.items() if k != "receipt_sha256"})


def audit_physical(receipt, raw, scene, models, alive, ops):
    """Validate every admitted physical interpretation and per-member support."""
    assert raw_receipt_hash(receipt) == receipt["receipt_sha256"]
    assert receipt["scene"]["projected"] == scene
    assert receipt["source_models"] == models and receipt["alive_hypotheses"] == alive
    bindings = binding_inventory(raw, scene)
    assert bindings == receipt["binding_inventory"]
    groundings = receipt["groundings"]
    assert len(groundings) == len(bindings["bindings"])
    answers = []
    for i, (binding, g) in enumerate(zip(bindings["bindings"], groundings)):
        assert g["binding_index"] == i
        inv = interpretations(models, alive, binding, ops)
        assert inv == g["interpretation_inventory"]
        if not any(scene["membership"][binding["class_id"]].values()):
            assert g["scope"] is None and g["evaluation"] is None and g["refusal"]
            continue
        scope = scope_objects(scene, binding)
        assert scope == g["scope"], "exact independently reconstructed scope differs"
        evaluated = scope_evaluation(scene, binding, models, alive, ops)
        assert evaluated == g["evaluation"], "per-member proof or count-completion receipt differs"
        answers.append(evaluated["answer"])
    expected = answers[0] if len(answers) == 1 and bindings["refusal"] is None else None
    assert receipt["answer"] is expected
    return expected


class Attention:
    def __init__(self, models, operators, raw_inventory):
        self.models, self.operators = models, {o["id"]: o["table"] for o in operators}
        self.pool = tuple(worlds(4, (1, 2, 3)))
        self.raw = raw_inventory
        self.vectors = {canonical(h): tuple(predict_signature(self.operators[h["training_operator_id"]], h["program"]["steps"],
                                                             w, 4, *TRAIN_WINDOW) for w in self.pool)
                        for h in raw_inventory}
        assert len(self.vectors) == len(raw_inventory)
        self.alive = set(self.vectors)
        self.seen = set()
        self.rows = []

    def next(self):
        groups = set(self.vectors[k] for k in self.alive)
        best = (0, None)
        for i in range(len(self.pool)):
            if i in self.seen:
                continue
            yes = sum(g[i] for g in groups)
            score = min(yes, len(groups) - yes)
            if score > best[0]:
                best = (score, i)
        return best[1]

    def observe(self, index, label):
        assert index == self.next()
        before = len(self.alive)
        self.seen.add(index)
        if label is not None:
            self.alive = {h for h in self.alive if self.vectors[h][index] == label}
        self.rows.append({"index": index, "label": label, "before": before, "after": len(self.alive)})
        assert self.alive

    def verify(self, state):
        verify_state_hashes(state)
        learning = state["learning"]
        a = [canonical(h) for h in learning["alive"]]
        assert len(a) == len(set(a)) and set(a) == self.alive
        assert learning["raw_candidates"] == len(self.raw) and learning["measured"] == len(self.rows)
        groups = len({self.vectors[h] for h in self.alive})
        assert learning["behavior_classes"] == groups and learning["next"] == self.next()
        assert learning["both_polarities"] == ({r["label"] for r in self.rows} >= {True, False})
        assert learning["eligible"] == bool(self.alive and groups == 1 and self.next() is None and learning["both_polarities"])
        if self.next() is not None:
            assert tuple(state["next_world"]) == self.pool[self.next()]


class StreamAudit:
    """Independent exact frozen population, raw interpretation, chunk hash chain,
    and per-answer replay. Constant-memory over the holdout denominator."""
    def __init__(self, manifest, raw, scene, models, alive, ops, denominator):
        self.manifest = manifest
        self.stream_id = manifest["stream_id"]
        assert self.stream_id == manifest["manifest_sha256"] == sha({k: v for k, v in manifest.items() if k not in ("stream_id", "manifest_sha256")})
        assert manifest["source_models"] == models and manifest["alive_hypotheses"] == alive and manifest["operators"] == ops
        assert manifest["alias_scene"]["projected"] == scene and manifest["pool_sha256"] == denominator["heldout_pool_sha256"]
        assert manifest["denominator"] == denominator["heldout_pool_per_group"] and manifest["max_chunk"] == 4096
        assert manifest["actual_a8_occupancy_attested_for_batch"] is False and manifest["world_commitment"] is False
        binding = binding_inventory(raw, scene)
        assert binding == manifest["binding_inventory"] and binding["refusal"] is None
        self.frame = binding["bindings"][0]
        self.inv = interpretations(models, alive, self.frame, ops)
        assert manifest["interpretation_inventory"] == self.inv
        assert all(i["refusal"] is None for i in self.inv), "not all source-model alternatives interpret frozen heldout raw"
        self.tables = {o["id"]: o["table"] for o in ops}
        self.pairs = {(i["operator_id"], tuple(i["hypothesis"]["program"]["steps"])) for i in self.inv}
        self.chain = sha(["a9z-stream-chain-v1", self.stream_id])
        self.offset = 0
        self.chunks = 0
        self.digest = hashlib.sha256()
        self.teacher_digest = hashlib.sha256()
        self.answered = self.correct = self.wrong = self.positive = 0
        self.raw = raw
        self.expected_pool = iter(worlds(5, (4,)))

    def check_chunk(self, block, receipt):
        assert 0 < len(block) <= 4096 and receipt["count"] == len(block) == len(receipt["answers"])
        assert receipt["offset"] == self.offset and receipt["next_offset"] == self.offset + len(block)
        assert receipt["stream_id"] == self.stream_id == receipt["manifest_sha256"]
        assert receipt["previous_chain_sha256"] == self.chain
        assert receipt["worlds_sha256"] == sha(block) and receipt["interpretation_inventory"] == self.inv
        assert receipt["actual_a8_occupancy_attested_for_batch"] is False
        core = {k: v for k, v in receipt.items() if k not in ("chunk_body_sha256", "chain_sha256", "receipt_sha256")}
        assert receipt["chunk_body_sha256"] == sha(core)
        self.chain = sha([self.chain, self.offset, len(block), receipt["worlds_sha256"], receipt["chunk_body_sha256"]])
        assert self.chain == receipt["chain_sha256"] and raw_receipt_hash(receipt) == receipt["receipt_sha256"]
        for w, actual in zip(block, receipt["answers"]):
            assert tuple(w) == next(self.expected_pool), "heldout order mismatch"
            a, b = self.frame["endpoints"]
            options = {predict_signature(self.tables[op], steps, w, 5, a, b) for op, steps in self.pairs}
            expected = next(iter(options)) if len(options) == 1 else None
            assert actual is expected, "independent raw program replay differs"
            y = signature_label(self.raw, w, 5, a, b)
            assert type(y) is bool and (actual is None or type(actual) is bool)
            self.answered += actual is not None
            self.correct += actual is y
            self.wrong += actual is not None and actual is not y
            self.positive += y
            self.digest.update(canonical((w, y, actual)) + b"\n")
            self.teacher_digest.update(canonical((w, y, y)) + b"\n")
        self.offset += len(block)
        self.chunks += 1

    def finish(self, receipt):
        assert next(self.expected_pool, None) is None
        assert receipt["stream_id"] == receipt["manifest_sha256"] == self.stream_id
        assert receipt["denominator"] == receipt["verified_offsets"] == self.offset == self.manifest["denominator"]
        assert receipt["pool_sha256"] == self.manifest["pool_sha256"] and receipt["chunk_count"] == self.chunks
        assert receipt["final_chain_sha256"] == self.chain and raw_receipt_hash(receipt) == receipt["receipt_sha256"]
        assert receipt["actual_a8_occupancy_attested_for_batch"] is False
        return {"denominator": self.offset, "answered": self.answered, "correct": self.correct, "wrong_answered": self.wrong,
                "teacher_positive": self.positive, "teacher_negative": self.offset - self.positive,
                "digest": self.digest.hexdigest(), "teacher_expected_digest": self.teacher_digest.hexdigest(),
                "chunks": self.chunks, "manifest_sha256": self.stream_id, "final_chain_sha256": self.chain}


if __name__ == "__main__":
    from instrument import recipe, project_independent
    from teacher import trajectories, NEW
    s = project_independent(recipe(trajectories((21,), 4), "a9z-audit-fixture", (0, 3)))
    b = binding_inventory(NEW, s)
    assert b["refusal"] is None
    assert len(scope_objects(s, b["bindings"][0])["objects"]) == 1
    print("independent typed binding/scope audit self-test passed")
