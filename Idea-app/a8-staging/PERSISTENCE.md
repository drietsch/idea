# A8 actual application persistence integration

Actual production-module source: [evidence.rs](../../Rust-Research/src/idea/evidence.rs) and [evidence_store.rs](../../Rust-Research/src/idea/evidence_store.rs). The former is the staged pure policy with serialization added; the latter extends the existing IDEA Store with an append-only evidence namespace and Grafeo edges. This is a bounded vertical slice, not a finished A8 milestone or general world learner.

## Operations

Public local Store methods (calling from Rust or local stdio):

- evidence-init: id; creates the namespaced immutable ledger.
- evidence-apply: id and mutation object: source registration, observation, correction or actual A7 passage link. Sources attest their origin; adapters/operators must verify it independently. Do not expose source registration/observation/correction as anonymous remote actions.
- evidence-view: id; full immutable metadata, observations and revision digest. (Potentially sensitive source details; local/authorized callers only.)
- evidence-assess: id and event object; four-way scoped world evidence assessment. Explicitly not a statement of absolute world truth.
- evidence-hypotheses-register: id, set, spec; immutable supplied finite competing hypotheses. Predictions are typed event-truth pairs. Not a learned procedure induction claim.
- evidence-next: id, set, experiments; choose discriminatory candidate from the explicit allowed list, show supporting/counterexample/conflict/missing evidence at the current revision. Never automatically activate a procedure or create observations.

JSONL protocol requests use exactly these op names. See [persistence-demo.py](persistence-demo.py) for executable authored synthetic fixture. Run with a fresh disposable DB; the demo is designed for one run only. Use separate cold process to query the same revision after close:

    python3 Idea-app/a8-staging/persistence-demo.py | Rust-Research/target/debug/idea /tmp/a8-demo.grafeo serve
    Rust-Research/target/debug/idea /tmp/a8-demo.grafeo evidence-view a8-demo

See tests in evidence_store.rs; they exercise actual Grafeo storage, independent positive/negative fixture measurements, conflict, exact scope, same-source correction, preserved history, artifact digest rejection, hypothesis selection, cold recovery, and both physical and semantic logical tamper checks. The A7 passage-link test requires the restored verified Phase33 chart artifact and uses an authored sentence, not held-out evaluation content.

## Persistence and trust contract

The store writes immutable records in one committed Grafeo batch via the existing content-addressed commit mechanism. Source registration, observation, artifact, correction and sequence links have physical edges. Observations must reference a registered same-world source, appropriate coverage enum and an inline UTF-8 artifact matching raw SHA-256, with a nonempty evidence locator. Correction commits replacement plus supersession atomically, retaining both histories. Actual source authenticity, semantic correspondence of payload to labels, verified identity binding and full coverage are caller-attested, not proven by a matching digest.

Readers rebuild the ledger from contiguous immutable sequence keys and check expected provenance edges, canonical record values, source/observation/correction rules and artifact linkage. Existing Store::open checks batch digests and physical edges; A8 logical validation happens on A8 access. A7 passage links are recovered through actual discourse_view and verified against its persisted source/claim/span; A7 cannot yet ground occurrence time, so such links stay unprojected rather than inventing time/identity. Dictionary/WordNet evidence remains in its own namespace. World queries match exact explicit event identity only.

This source does not read raw test datasets; tests use authored fixtures. It does not add a remote acquisition adapter, learn hypothesis programs, verify an external sensor's identity, establish clock or event-domain closure, or ground arbitrary raw-text requirements. There is no proof of external truth. After the A7/A8 integration, the next gate needs independently verified observation interfaces and binding, program-backed hypotheses, independently held-out novel human-language/grounding cases and full regression.
