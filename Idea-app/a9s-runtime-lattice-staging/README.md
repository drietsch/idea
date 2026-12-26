# A9s runtime lexical quotient interface

This distinct Rust module (`Rust-Research/src/idea/a9s_lattice.rs`) adapts actual registered A9r lexical source replay to the exact syntax-level quotient prototyped in `Idea-app/a9s-lexical-quotient-staging/`. No change to A9r. A9s class identity is an exact syntax interface, never a selected member reading, word sense, semantic equivalence, or world fact.

Each `A9sReadingClass` binds the identical raw byte start/end/surface, exact lemma and its SHA, UPOS, XPOS and full feature map, using `a9s-class-` plus canonical JSON SHA256 of those eight fields. Different spans, bytes, lemmas, POS or features remain separate. The complete original `source_lattice:A9rLattice` remains embedded once, with its exact current-source replay, physical source artifact pin and canonical receipt digest. Every original member is represented by its exact ID in exactly one class; each class has sorted all-member and admitted-member ID lists. It is admitted iff at least one original separately source-replayed member is admitted. No weak member is upgraded; each exact-form-attestation and source evidence distinction stays in the source lattice. Weak-only classes remain candidates so a parser cannot hide an alternative. No raw source observation is inferred from quotient membership.

The `A9sToken` preserves original byte spans, kind, orthographic-versus-overlap indicator, all wrapper paths as exact compact IDs and reuse/admission/alignment flags bound to full original source records at the same span index, and a canonical digest of the original full morphology receipt. Original punctuation, unknown spans, weak/unaligned wrapper paths, and source diagnostics remain explicit. Reusable wrappers stay blockers for a composer that cannot model them; no wrapper quotient merges or suppresses an alternative. Class counts per span are compared to the same fixed budget of 8. If exceeded, the complete class/member inventory is still returned and `fixed_class_cap_satisfied:false` means the composer must abstain. Upstream A9r refusals return `abstain_source_lexical_lattice`, no tokens, and retain full source refusal/diagnostics. Input and source inventory limits remain those of A9r.

Internal API:

```rust
pub(super) fn a9s_partition(raw: &str, source_lattice: A9rLattice,
                             source_replay: Value) -> Res<A9sLattice>;
pub(super) fn a9s_verify_partition(raw: &str, lattice: &A9sLattice) -> Res<Value>;
impl Store {
    pub(super) fn a9s_lexical_lattice(&self, text: &str) -> Res<A9sLattice>;
    pub(super) fn a9s_lexical_lattice_verify(&self, text: &str,
                                             receipt: &A9sLattice) -> Res<Value>;
    pub fn a9s_lexical_lattice_json(&self, text: &str) -> Res<Value>;
    pub fn a9s_lexical_lattice_verify_json(&self, text: &str,
                                           receipt: Value) -> Res<Value>;
}
```

The actual Store entry point first computes the exact A9r source lattice and invokes its actual current registered-source replay. It then builds the class lattice and independently verifies the partition. No caller-supplied JSON source is an authenticator. The independent partition checker uses its own canonical source/class key reconstruction and digest, not the producer or grouping/key helper; verifies every source/member/wrapper receipt ID against exact input, raw UTF-8 tokenization and source metadata, exact source replay linkage, complete membership (total/disjoint), each class member's exact key, all admitted witness references against original flags, every member pair's exact equivalence relation, original wrapper/morphology references, all counts, cap and diagnostics. It does not assert source external authenticity or semantic correctness; actual Store source replay is its precondition. Independent compositional checker must separately verify exact class-level tree/placement completeness and all member witnesses.

`A9sLattice` schema `idea-a9s-class-lattice-v1`; complete source `lexical_class_lattice_candidates`, even when the class cap is exceeded (explicit false flag); upstream refusal `abstain_source_lexical_lattice`. Receipt ID `a9s-lattice-` plus canonical sorted complete JSON SHA minus its receipt ID. `source_lattice_sha256` uses canonical sorted JSON Value of full original lattice. Distinct from A9r result schemas and proof identities. All human-semantics/world/classic-weights/semantic-equivalence/sense-resolution flags false. The direct JSON endpoint returns the entire class lattice including original source once or a small explicit whole transport refusal if over 3 MiB (below the application's 4 MiB replay request limit). Never returns partial source members or classes represented as complete. The integrated app should not duplicate the full source lattice as a sibling receipt, since it is already bound inside this class lattice.

## Authored native mechanics fixtures

Five tests exercise exact typed source-shaped **invented** controls: 12 members→5 classes, 9 admitted→4 admitted classes; both wrapper paths retained, only exact class grouping; 9 distinct features stay 9 with unchanged cap 8; UTF-8 distinct-case lemmas, repeated spans and missing punctuation remain distinct; upstream refusal/malformed/stale/duplicate source fail closed; independently resealed class-member/key/admission/wrapper/morphology/source-evidence/semantic-flag tamper variants fail. The literal cases and fake IDs are already exposed development mechanics, not actual human observations or independent held-out evidence. `AUTHORED-EXPOSURE.json` records exact normalized fixture/ID hashes, and `make_exposure.py --native-log` additionally records all exact generated synthetic typed outputs from the focused actual native tests. Actual Store/CLI behavior and any independent fresh raw English evaluation must be verified separately on the new frozen candidate; no broad language claim follows from these tests.

### Focused native verification (completed)

All five authored pure lattice tests passed on the actual integrated shared native test executable SHA256 `cb37ba2ac6c33d3265bb6ed7d81a8dc161ca922e5303a07607208012cf553a55` (246-test shared suite: 246 passed, zero failures). Focused invocation filtered the exact `idea::a9s_lattice::tests` group with `--nocapture --test-threads=1`: 5 passed, 0 failed, 241 filtered out, 0.05 seconds. The exact native output contains 12 synthetic source-shaped/quotient and tamper fixtures; generated exposure delta `AUTHORED-EXPOSURE-ACTUAL.json` includes 348 normalized text and 222 ID hashes (SHA256 `1f7d0347806dc544932913eab9af040e97b14ed9a80c002628d0d8e965ad5bee`). No Store, database, actual raw query, new corpus or Cargo invocation was involved in this focused replay. The prospective direct five-probe runtime smoke remains unexecuted; root owns the separate integrated composition diagnostics and actual application verification.
