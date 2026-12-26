#!/usr/bin/env python3
"""Independent authored A8 interval-instrument requests and artifact audit.

All requests contain only witnessed point cells, typed transition observations,
explicit membership and scope-complete certificates. Latent simulator
trajectories are never serialized to the Store. For each physical response,
read back the actual A8 ledger and independently reconstruct all evidence
references, exact hashes, source lineage, negative extent, coverage continuity,
and compatibility of partial logs with a discrete binary trajectory.
"""
import copy
import hashlib
import json
from teacher import canonical

MANIFEST = "a9z-interval-manifest-v1"
MEMBER = "a9z-class-cell-v1"
SAMPLE = "a9z-site-sample-v1"
TRANSITION = "a9z-directed-transition-v1"
ABSENT = "a9z-directed-transition-absence-v1"
COVERAGE = "a9z-complete-transition-log-v1"
MANIFEST_TIME = "a9z-manifest-scope"


def digest_bytes(b):
    return hashlib.sha256(b).hexdigest()


def rust_bytes(value):
    """Struct-order serde_json::to_vec, not sorted JSON map order."""
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), sort_keys=False).encode("utf-8")


def sha_struct(value):
    return digest_bytes(rust_bytes(value))


def ordered(value, fields):
    assert set(value) == set(fields), (set(value), set(fields))
    return {k: value[k] for k in fields}


def event(w, p, a, theme, t, recipient=None):
    return {"world": w, "predicate": p, "agent": a, "theme": theme, "time": t, "recipient": recipient}


def event_from_payload(p):
    """Independent schema/event semantic binding, including explicit extent."""
    typ = p["schema"]
    if typ == MANIFEST:
        m = p["manifest"]
        e = event(m["world"], "a9z-interval-manifest", m["world"], m["world"], MANIFEST_TIME)
        value, locator = True, "manifest"
    elif typ == MEMBER:
        e = event(p["world"], "a9z-class-member", p["object"], p["class"], MANIFEST_TIME)
        value, locator = p["member"], "class"
    elif typ == SAMPLE:
        e = event(p["world"], "a9z-site-sample", p["object"], p["site"], f'tick-{p["time"]:02d}')
        value, locator = p["present"], "sample"
    elif typ in (TRANSITION, ABSENT):
        e = event(p["world"], "a9z-directed-transition", p["object"], p["from"], f'tick-{p["time"]:02d}', p["to"])
        value, locator = typ == TRANSITION, ("transition" if typ == TRANSITION else "transition-absence")
    elif typ == COVERAGE:
        e = event(p["world"], "a9z-unlisted-transition", p["object"], p["places"][0], f'interval-{p["interval"]}', p["places"][1])
        # Exact negative extent covers only OTHER, unlisted transitions; not
        # a false claim of zero transitions when the certificate has witnesses.
        value, locator = False, "complete-log"
    else:
        raise ValueError(f"unrecognized typed interval artifact {typ}")
    assert type(value) is bool
    return e, "Positive" if value else "Negative", "WitnessedOccurrence" if value else "FullNegativeCoverage", locator


def artifact(p, source, suffix=""):
    payload = canonical(p).decode("utf-8") + suffix
    h = digest_bytes(payload.encode("utf-8"))
    ev, truth, extent, loc = event_from_payload(p)
    o = {"source": source, "artifact": p["schema"], "artifact_digest": h, "evidence_locator": loc,
         "event": ev, "truth": truth, "extent": extent}
    return o, {"payload": payload, "digest": h}


def ordered_record(record):
    typ, body = next(iter(record.items()))
    if typ == "Source":
        return {typ: ordered(body, ("id", "world", "attestation"))}
    if typ == "Observed":
        body = ordered(body, ("source", "artifact", "artifact_digest", "evidence_locator", "event", "truth", "extent"))
        body["event"] = ordered(body["event"], ("world", "predicate", "agent", "theme", "time", "recipient"))
        return {typ: body}
    if typ == "Supersession":
        return {typ: ordered(body, ("old", "replacement", "reason"))}
    raise ValueError(f"unrecognized authored record {typ}")


class LedgerRecipe:
    def __init__(self, identity):
        self.identity = identity
        self.source = identity + "-instrument"
        self.mutations = []
        self.records = []
        self.payloads = {}
        self.add_source(self.source)

    def add_source(self, source):
        data = {"id": source, "world": self.identity, "attestation": "authored discrete simulator instrumentation; not externally authenticated"}
        self.mutations.append({"op": "source", "source": data})
        self.records.append({"Source": data})
        return len(self.records) - 1

    def append(self, payload, source=None, suffix=""):
        source = source or self.source
        o, a = artifact(payload, source, suffix)
        self.mutations.append({"op": "observe", "observation": o, "artifact": a})
        self.records.append({"Observed": o})
        self.payloads[a["digest"]] = a["payload"]
        return len(self.records) - 1

    def correct(self, old, payload, reason, suffix="\n"):
        source = self.records[old]["Observed"]["source"]
        o, a = artifact(payload, source, suffix)
        mutation = {"op": "correct", "old": old, "replacement": o, "artifact": a, "reason": reason}
        self.mutations.append(mutation)
        replacement = len(self.records)
        self.records.append({"Observed": o})
        self.records.append({"Supersession": {"old": old, "replacement": replacement, "reason": reason}})
        self.payloads[a["digest"]] = a["payload"]
        return replacement

    def payload(self, record):
        return json.loads(self.payloads[self.records[record]["Observed"]["artifact_digest"]])

    def expected_view(self):
        return {"schema": "a8-v1", "revision": len(self.records),
                "revision_digest": sha_struct([ordered_record(x) for x in self.records]),
                "records": self.records, "hypothesis_sets": [],
                "source_attestation": "caller_supplied_not_independently_authenticated"}

    def compare_actual_view(self, view):
        expected = self.expected_view()
        assert expected == view, "actual A8 ledger/revision differs from independent exact ordered artifact mutations"


def recipe(people, identity, interval, unseen=False, sample_times=None,
           witnessed_times=None, coverage_objects=None, manifest_edit=None, membership_missing=()):
    """Fresh observation recipe and record indexes; no full latent trajectory sent.

    people: sequence of complete simulator dicts {member,states}. In actual
    training and heldouts all discrete sites sampled and all transitions
    witnessed. Controls use explicit independently chosen observation subsets.
    Each A8 record id is predicted from new ledger's ordered append history.
    """
    assert people and len({len(p["states"]) for p in people}) == 1
    length = len(people[0]["states"])
    a, b = interval
    assert 0 <= a < b < length
    klass = "silver-class" if unseen else "moss-class"
    inside = "north-site" if unseen else "yard-site"
    outside = "other-site"
    scope = "watch-scope" if unseen else "window-scope"
    objects = [f"{identity}-o{i}" for i in range(len(people))]
    manifest = {
        "ledger": identity, "world": identity, "objects": objects, "classes": [klass],
        "places": [outside, inside], "clock": [0, length - 1],
        "intervals": [{"id": scope, "start": a, "end": b}],
        "aliases": [{"kind": "class", "id": klass, "text": "silver tile" if unseen else "moss token"},
                    {"kind": "place", "id": inside, "text": "north bay" if unseen else "yard"},
                    {"kind": "place", "id": outside, "text": "south bay" if unseen else "shed"},
                    {"kind": "interval", "id": scope, "text": "watch" if unseen else "window"}],
    }
    if manifest_edit:
        manifest_edit(manifest)
    r = LedgerRecipe(identity)
    r.manifest = manifest
    r.scope = scope
    r.inside, r.outside = inside, outside
    r.members, r.samples, r.transitions, r.coverage = {}, {}, {}, {}
    r.append({"schema": MANIFEST, "manifest": manifest})

    for i, (obj, person) in enumerate(zip(objects, people)):
        if i not in membership_missing:
            r.members[obj] = r.append({"schema": MEMBER, "world": identity, "object": obj, "class": klass, "member": person["member"]})
        states = person["states"]
        times = tuple(range(length)) if sample_times is None else tuple(sample_times.get(i, ()))
        for t in times:
            for site, site_value in ((outside, False), (inside, True)):
                idx = r.append({"schema": SAMPLE, "world": identity, "object": obj, "site": site,
                                "time": t, "present": states[t] is site_value})
                r.samples[obj, t, site] = idx
        witness = set(range(1, length)) if witnessed_times is None else set(witnessed_times.get(i, ()))
        for t in sorted(witness):
            if states[t] != states[t - 1]:
                r.transitions[obj, t] = r.append({"schema": TRANSITION, "world": identity, "object": obj,
                                                   "from": inside if states[t - 1] else outside,
                                                   "to": inside if states[t] else outside, "time": t})
        if coverage_objects is None or i in coverage_objects:
            start_site, end_site = inside if states[a] else outside, inside if states[b] else outside
            p = {"schema": COVERAGE, "world": identity, "object": obj, "places": [outside, inside],
                 "interval": scope, "start": a, "end": b, "start_site": start_site, "end_site": end_site,
                 "start_sample_record": r.samples[obj, a, start_site], "end_sample_record": r.samples[obj, b, end_site],
                 "transition_records": [r.transitions[obj, t] for t in sorted(witness) if a < t <= b and (obj, t) in r.transitions]}
            r.coverage[obj] = r.append(p)
    return r


def _validate_manifest(m, identity):
    assert m["ledger"] == m["world"] == identity
    assert 1 <= len(m["objects"]) <= 4 and 1 <= len(m["classes"]) <= 8 and len(m["places"]) == 2
    assert 1 <= len(m["intervals"]) <= 8 and 1 <= len(m["aliases"]) <= 64
    assert 0 <= m["clock"][0] < m["clock"][1] <= 20
    intervals = {i["id"]: (i["start"], i["end"]) for i in m["intervals"]}
    typed = list(m["objects"]) + list(m["classes"]) + list(m["places"]) + list(intervals)
    assert len(typed) == len(set(typed)) and identity not in typed
    assert len(intervals) == len(m["intervals"])
    assert all(m["clock"][0] <= a < b <= m["clock"][1] for a, b in intervals.values())
    assert len({canonical(a) for a in m["aliases"]}) == len(m["aliases"])
    inventory = {"class": m["classes"], "place": m["places"], "interval": intervals}
    assert all(a["id"] in inventory[a["kind"]] and a["text"].strip() == a["text"] and a["text"] for a in m["aliases"])
    return intervals


def project_independent(r):
    """Exact independent typed A8 projection, not a call to staged Rust code.

    Reconstructs every manifest, source, observation, artifact, correction and
    evidence hash; backward state reachability checks partial log consistency.
    """
    view = r.expected_view()
    records = view["records"]
    revision = view["revision"]
    revision_digest = view["revision_digest"]
    inactive, sources, active, keyed_events = set(), {}, [], set()
    for i, record in enumerate(records):
        if "Source" in record:
            s = record["Source"]
            assert s["id"] not in sources and s["world"] == r.identity and s["attestation"]
            sources[s["id"]] = i
        elif "Supersession" in record:
            p = record["Supersession"]
            old, new = p["old"], p["replacement"]
            assert old not in inactive and old < new and new == i - 1 and p["reason"]
            a, b = records[old]["Observed"], records[new]["Observed"]
            assert a["source"] == b["source"] and a["event"] == b["event"] and a["artifact_digest"] != b["artifact_digest"]
            inactive.add(old)
    for i, record in enumerate(records):
        if i in inactive or "Observed" not in record:
            continue
        o = record["Observed"]
        source_index = sources[o["source"]]
        assert source_index < i and o["event"]["world"] == r.identity
        payload = r.payloads[o["artifact_digest"]]
        assert digest_bytes(payload.encode("utf-8")) == o["artifact_digest"]
        p = json.loads(payload)
        ev, truth, extent, locator = event_from_payload(p)
        assert [o[k] for k in ("event", "truth", "extent", "artifact", "evidence_locator")] == [ev, truth, extent, p["schema"], locator]
        key = canonical(ev)
        assert key not in keyed_events, "duplicate/conflicting active source event"
        keyed_events.add(key)
        rd, sd = sha_struct(ordered_record(record)), sha_struct(ordered_record(records[source_index]))
        eid = sha_struct([r.identity, revision_digest, i, rd, sd, o["artifact_digest"]])
        evidence = {"id": eid, "record_id": i, "source": o["source"], "source_record_id": source_index,
                    "source_record_sha256": sd, "artifact_digest": o["artifact_digest"], "record_sha256": rd,
                    "locator": locator, "event": ev, "truth": truth, "extent": extent}
        active.append((p, evidence))
    mfs = [(p, e) for p, e in active if p["schema"] == MANIFEST]
    assert len(mfs) == 1
    manifest, me = mfs[0][0]["manifest"], mfs[0][1]
    intervals = _validate_manifest(manifest, r.identity)
    membership = {c: {} for c in sorted(manifest["classes"])}
    objects = {o: {"samples": [], "witnesses": [], "negative_transitions": [], "certificates": []}
               for o in sorted(manifest["objects"])}
    evidence = [me]
    # Site booleans are relative to manifest order, not a lexical word.
    site = {s: bool(i) for i, s in enumerate(manifest["places"])}
    for p, e in active:
        typ = p["schema"]
        if typ == MANIFEST:
            continue
        evidence.append(e)
        assert p["world"] == r.identity
        obj = objects[p["object"]]
        if typ == MEMBER:
            assert p["object"] not in membership[p["class"]]
            membership[p["class"]][p["object"]] = p["member"]
        elif typ == SAMPLE:
            assert manifest["clock"][0] <= p["time"] <= manifest["clock"][1]
            obj["samples"].append({"record": e, "time": p["time"], "site": site[p["site"]], "present": p["present"]})
        elif typ in (TRANSITION, ABSENT):
            assert manifest["clock"][0] < p["time"] <= manifest["clock"][1] and p["from"] != p["to"]
            obj["witnesses" if typ == TRANSITION else "negative_transitions"].append({
                "record": e, "time": p["time"], "from": site[p["from"]], "to": site[p["to"]]})
        elif typ == COVERAGE:
            assert p["places"] == manifest["places"] and (p["start"], p["end"]) == intervals[p["interval"]]
            obj["certificates"].append({"record": e, "interval": p["interval"], "start": p["start"], "end": p["end"],
                   "start_site": site[p["start_site"]], "end_site": site[p["end_site"]],
                   "start_sample_record": p["start_sample_record"], "end_sample_record": p["end_sample_record"],
                   "transition_records": p["transition_records"]})
    for cells in membership.values():
        assert set(cells) == set(objects), "missing explicit class membership"
    membership = {c: dict(sorted(cells.items())) for c, cells in membership.items()}
    for obj in objects.values():
        obj["samples"].sort(key=lambda s: (s["time"], s["site"]))
        obj["witnesses"].sort(key=lambda w: w["time"])
        obj["negative_transitions"].sort(key=lambda w: (w["time"], w["from"], w["to"]))
        obj["certificates"].sort(key=lambda c: c["interval"])
        assert len(obj["witnesses"]) + len(obj["negative_transitions"]) <= 32
        samples = {(s["time"], s["site"]): s for s in obj["samples"]}
        witnesses = {w["time"]: w for w in obj["witnesses"]}
        forbidden = {(w["time"], w["from"], w["to"]) for w in obj["negative_transitions"]}
        certs = {c["interval"]: c for c in obj["certificates"]}
        assert len(samples) == len(obj["samples"]) and len(witnesses) == len(obj["witnesses"])
        assert len(forbidden) == len(obj["negative_transitions"]) and len(certs) == len(obj["certificates"])
        cover_ticks = set()
        for c in certs.values():
            start, end = c["start"], c["end"]
            current = c["record"]["record_id"]
            source = c["record"]["source"]
            for t, site_value, rid in ((start, c["start_site"], c["start_sample_record"]),
                                       (end, c["end_site"], c["end_sample_record"])):
                endpoint = samples[t, site_value]
                assert endpoint["present"] is True and endpoint["record"]["record_id"] == rid < current
                assert endpoint["record"]["source"] == source, "coverage endpoint source differs"
            inside = [w for t, w in sorted(witnesses.items()) if start < t <= end]
            assert [w["record"]["record_id"] for w in inside] == c["transition_records"], "coverage witness inventory differs"
            assert all(w["record"]["record_id"] < current and w["record"]["source"] == source for w in inside)
            assert all(w["record"]["truth"] == "Positive" for w in inside)
            # Direct trajectory reconstruction for complete covered intervals.
            state = c["start_site"]
            for w in inside:
                assert state == w["from"]
                state = w["to"]
            assert state == c["end_site"]
            cover_ticks.update(range(start + 1, end + 1))
        lo, hi = manifest["clock"]
        allowed = {t: {s for s in (False, True) if all(x["present"] == (s == key[1]) for key, x in samples.items() if key[0] == t)}
                   for t in range(lo, hi + 1)}
        # Backward finite state constraints independent of the forward Rust DP.
        reachable = allowed[hi]
        for t in range(hi, lo, -1):
            pairs = {(old, new) for old in allowed[t - 1] for new in reachable if (t, old, new) not in forbidden}
            if t in witnesses:
                w = witnesses[t]
                pairs &= {(w["from"], w["to"])}
            elif t in cover_ticks:
                pairs = {(old, new) for old, new in pairs if old == new}
            reachable = {old for old, new in pairs}
            assert reachable, "no simulator trajectory consistent with observed samples, witnesses and coverage"
        assert reachable
    # Manifest uses declared Rust struct order even though artifact JSON is
    # sorted; recompute exact projected scene serialization and hashes.
    manifest = ordered(manifest, ("ledger", "world", "objects", "classes", "places", "clock", "intervals", "aliases"))
    manifest["intervals"] = [ordered(i, ("id", "start", "end")) for i in manifest["intervals"]]
    manifest["aliases"] = [ordered(a, ("kind", "id", "text")) for a in manifest["aliases"]]
    result = {"manifest": manifest, "ledger": r.identity, "revision": revision, "revision_digest": revision_digest,
              "membership": membership, "objects": objects, "evidence": evidence, "scene_digest": "",
              "world_truth_attested": False, "external_source_authenticated": False}
    result["scene_digest"] = sha_struct(result)
    return result


def compare_actual_scene(r, result):
    expected = project_independent(r)
    assert expected == result, "independent exact projected scene/receipt mismatch"
    return expected


def directed_member(scene, obj, steps, place, interval):
    """Independent per-member tri-state proof with exact witness/certificate IDs."""
    m = scene["manifest"]
    site = m["places"].index(place)
    scope = next(i for i in m["intervals"] if i["id"] == interval)
    start, end = scope["start"], scope["end"]
    data = scene["objects"][obj]
    witnesses = [w for w in data["witnesses"] if start < w["time"] <= end]
    # Enumerate ordered index choices rather than incremental subsequence scan.
    from itertools import combinations
    for chosen in combinations(witnesses, len(steps)):
        observed = ["toward" if int(w["to"]) == site else "away" for w in chosen]
        if observed == list(steps):
            return True, [w["record"]["id"] for w in chosen], None
    cov = next((c for c in data["certificates"] if c["interval"] == interval), None)
    if cov is not None:
        return False, [w["record"]["id"] for w in witnesses], cov["record"]["id"]
    return None, [w["record"]["id"] for w in witnesses], None


if __name__ == "__main__":
    from teacher import trajectories
    r = recipe(trajectories((16 + 5, 0), 4), "a9z-instrument-self-test", (0, 3))
    assert len(r.mutations) <= 128
    p = project_independent(r)
    assert directed_member(p, r.manifest["objects"][0], ("away", "toward"), r.inside, r.scope)[0] is True
    assert directed_member(p, r.manifest["objects"][1], ("away", "toward"), r.inside, r.scope)[0] is False
    print(json.dumps({"records": len(r.records), "scene_digest": p["scene_digest"], "self_test": "passed"}))
