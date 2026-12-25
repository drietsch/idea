# Phase 37 — same sentence, different world history, no weight dependence

**All five preregistered gates passed.** The machine acquired a new executable temporal meaning while retaining all six prior programs, then interpreted exactly the same raw controlled sentence according to the observed history, even when artificial search-priority counts were reversed or removed. This is a deliberately bounded synthetic acceptance experiment, not full human English understanding.

## A newly invented temporal procedure
The simulator supplies observations of relationship membership at three ordered instants. It does not give the meaning of `return` to the Rust learner. From 640 training-world histories and an external query/counterexample interface, the learner synthesized:

```text
return(x) := (holding_before(x) AND NOT holding_during(x) AND holding_after(x))
             OR (located_before(x) AND NOT located_during(x) AND located_after(x))
```

This is an executable relation over changes to world states: a previously held relationship ceases, then is restored. The relation can refer to an institutional role or a location without storing a vector for the word. The machine discovered both terms through counterexamples: 5 distinguishing queries, 22 actual counterexample feedback records, 1 complete validation (1,311 oracle outcome checks total, including search/validation cost). All six Phase36 procedures were recovered from the original immutable graph and retained unchanged in the new graph; no prior meaning was overwritten. The prior graph and its prior evidence remain separate, not retroactively replaced. Native Rust/Grafeo, no neural weights, pretrained embeddings, or LLM.

The raw controlled English interface supplies named actor recognition and minimal regular `-ed` morphology, not general syntax/semantics. The target word identity `return` is known, but its temporal program is inferred. Observables and the DSL are supplied in the experiment; not autonomous raw sensory interpretation.

## Stronger architecture acceptance: fixed text, changing world evidence

The exact same sentence is interpreted in every case: **“Mira returned to the office.”** The two candidate targets are the same physical room and institutional role. In each world, temporal relationship evidence is different. Candidate office senses are executed jointly with `return`; a missing observation yields Unknown, never presumed False. This is strong three-valued logic, and a meaning is uniquely asserted only where exactly one candidate is proven and no unknown rival remains.

| Grounded history | Result |
|---|---|
| Mira was in the room, left, and entered again; no comparable role change | Unique physical office (room) |
| Mira held the office, ceased holding it, and resumed; no comparable spatial return | Unique institutional office (role) |
| Spatial middle observation missing | Abstain |
| Institutional middle observation missing | Abstain |
| Both restoration sequences observed | Ambiguous |
| Neither restoration sequence observed | Contradiction |
| One proven restoration but a still-possible competitor lacks an observation | Abstain |

Every scenario was tested with arbitrary search-priority counts [1000,1], reversed [1,1000], and removed. This actually reversed the order of executing candidate programs (0,1 to 1,0), but all seven **asserted meanings, supporting procedure hashes and per-candidate evidence truth states were invariant**. These numbers allocate attention, not semantic content. Conversely, swapping or removing the actual observed history changes the conclusion. This is testable evidence for the architecture's separation of semantics from search priority in the declared world, not a proof that every future component is necessarily weight-independent.

## Independent verification
- Immutable model, source and protocol saved before generating 1,024 new complete histories (different seed, disjoint IDs) and the seven scenario records. All 1,024 return outcomes matched independent test labels; all seven scenario certificates and count tests passed. No model changes after freeze.
- Independent Python checker reinterpreted the emitted programs with strong Kleene logic, independently verified 28 feedback/acceptance events, held-out outcomes and each scenario/candidate truth certificate. Three Rust unit tests passed.
- Cold Grafeo digest `9d3fbe687f52155d206795c819a41968defb4b2ab2f5c4b3e2809954e1e6a8c6`; independent cold full result replay byte-identical. All six prior program bodies unchanged.
- Supplied sensor observations, the synthetic environment and bounded grammar substantially simplify the task. This is not a spontaneous human-language benchmark or a claim that the system now understands all English. It is an executable architectural experiment.

**Next**: genuine belief/definition revision across changed world conditions with versioned contexts and earlier knowledge retained; new procedure synthesis and reuse, richer temporal and physical/social observations, automatic grammar and reference learning, formal checks. We should preserve this invariant: search budget/preferences may change what is investigated first, never what is asserted true from the same evidence.
