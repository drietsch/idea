# A9z interval evidence projection — isolated Rust staging

Status: a stageable Rust adapter, **not integrated into canonical IDEA Store**, not yet exercised through actual Grafeo persistence or CLI, not evidence of human English competence. It implements the typed transition/coverage boundary from `../../a9z-interval-events/PROSPECTIVE-PLAN.md` with the actual A8 `Ledger`, `Observation`, `Record`, `Truth` and `Extent` source included by path for isolated tests. No changes to A8, A9x, A9y or their prior freezes.

## Wire contract

`Manifest` has ledger/world identity, 1–4 unique objects, 1–8 classes, exactly two distinct sites, clock `[lo,hi]` with `0 <= lo < hi <= 20`, 1–8 independently identified intervals (`start < end`, exact `(start,end]` scope), and 1–64 class/place/interval alias witnesses. Object/class/site/interval IDs are disjoint. Ambiguous same-text aliases are retained for downstream raw-binding enumeration, not resolved in projection. Scope must be an exact manifest interval ID; coverage is not synthesized for overlapping/subinterval scopes. A9z added a conservative 2,048-record hard cap per A8 view before actual freeze. It is not a changed A9x/A9y limit. All active A9z observations for the world are validated, including nonselected classes/sites/intervals. Each object has at most 32 directed transition witness/negative records in the world clock; A8 artifact cap is 1 MiB. Incomplete membership is refusal, not false.

The `Payload` Rust enum is serde-tagged by exact `schema`; unknown fields and mismatched typed A8 events are rejected. `Payload::observation(source)` creates an Observation and ArtifactData for A8’s standard `observe`/`correct` API. A8 Truth/Extent values are actual enum spellings.

| Artifact schema | event predicate | theme / recipient | event time | truth / extent | locator |
|---|---|---|---|---|---|
| `a9z-interval-manifest-v1` | `a9z-interval-manifest` | world / null | `a9z-manifest-scope` | Positive / WitnessedOccurrence | manifest |
| `a9z-class-cell-v1` | `a9z-class-member` | class / null | `a9z-manifest-scope` | Positive / WitnessedOccurrence or Negative / FullNegativeCoverage | class |
| `a9z-site-sample-v1` | `a9z-site-sample` | site / null | `tick-XX` | Positive or Negative with corresponding extent | sample |
| `a9z-directed-transition-v1` | `a9z-directed-transition` | from-site / to-site | `tick-XX` | Positive / WitnessedOccurrence | transition |
| `a9z-directed-transition-absence-v1` | `a9z-directed-transition` | from-site / to-site | `tick-XX` | Negative / FullNegativeCoverage | transition-absence |
| `a9z-complete-transition-log-v1` | `a9z-unlisted-transition` | first manifest site / second manifest site | `interval-{interval-id}` | **Negative / FullNegativeCoverage** | complete-log |

Manifest event agent is world; all other event agents are the declared object. The artifact name in an A8 observation equals its schema exactly. Payload JSON is digested byte-for-byte, not normalized. Coverage certifies **absence of any additional unlisted transition** in its exact scoped log, not absence of all transitions. The coverage payload has world/object, exact ordered site pair, interval ID and endpoints, start/end sites, positive endpoint `start_sample_record` and `end_sample_record` record IDs, and exact chronologically ordered `transition_records` positive record IDs. The source must have explicitly witnessed the endpoint observations and all listed transitions; all referenced records must precede the certificate, be current active records from that same source, and be exactly the full positive witness inventory for that object in `(a,b]`. The scoped absence assertion, endpoints and witnesses are caller-attested, not externally authenticated. A negative transition at one exact tick can correct/revoke a positive witness via A8 same-event supersession; it forbids that directional edge but does not prove interval completeness. A separate incompatible positive or negative record for that same event causes refusal. A source may supply only partial observations and the checker may produce positive subsequence witnesses; no negative interval outcome without exact complete coverage.

## Integration boundary (next run only)

For actual Store integration, copy `src/lib.rs` as a sibling IDEA module, remove `#[path=...] pub mod a8`, replace it with `use super::evidence as a8`, and gate public helpers through actual Store methods. Do **not** make projected receipt construction an RPC operation accepting caller JSON. The function `project_verified_view` MUST receive only `self.evidence_view(ledger)?` and immutable graph artifact records from the actual Store, after A8 cold replay; the isolated library cannot authenticate an arbitrary caller-supplied JSON view. Illustrative canonical adapter:

```rust
fn a9z_scene_at_revision(&self, ledger: &str, world: &str, at: Option<usize>)
    -> Res<a9z_interval_evidence::ProjectedScene>
{
    valid_id(ledger)?;
    valid_id(world)?;
    let view = self.evidence_view(ledger)?;
    Ok(a9z_interval_evidence::project_verified_view(ledger, world, at, view, |digest| {
        let key = format!("evidence:{ledger}:artifact:{digest}");
        let row = self.book.get(&key).ok_or_else(|| "missing actual artifact".to_owned())?;
        let v = serde_json::json!({"kind":row.kind,"value":row.value,"links":row.links});
        serde_json::from_value(v).map_err(|e| e.to_string())
    })?)
}
```

The pure projection additionally rechecks full A8 view revision/hash/source-attestation schema, exact historical-prefix boundaries (no half correction), source/record lineage, active uniqueness, exact artifact kind/ledger link/content hash, event/truth/extent/name/locator equality, manifest scope, all class cells, all point/transition/certificate observations, complementarity of sites in the binary state model, chronological complete log continuity, positive endpoint references, exact covered positive witness inventory, and dynamic-programming existence of a compatible binary trajectory under the union of all active certificate constraints. It does not replay Grafeo record graph links itself: the actual `evidence_view` does. It never uses `Passage` or `LexicalPrior` as physical evidence. `ProjectedScene` is `Serialize` only with private fields. Each evidence ID is the digest of `(ledger, revision_digest, record_id, record SHA, source record SHA, artifact SHA)`. The scene digest hashes the serialized scene with its digest field initially empty. A correction invalidates the current scene/evidence IDs even for same-value observations. Historical replay reconstructs exact original scene from the actual immutable prefix; current activation must separately reproject and require equality. Corrected endpoint/witness IDs invalidate existing certificates until explicitly superseded. No historical deletion.

`object_views(class,place,interval)` returns every declared object, explicit membership, sorted unique positive inside-only `DirectedWitness` records (`toward=true` iff its actual destination is the requested site), and `CoveragePin` only for exact interval identity. No query meaning is inferred from alias text. `complete_signature(class,place,interval,length)` admits length 4 or 5 only when world clock and interval exactly `[0,length-1]`, every object has a validated complete certificate, and restrictor nonempty. It reconstructs state from start and explicit transitions, then sorts the typed bit signatures (membership bit index `length`). This is never point interpolation. `evaluate(..., program:&[bool])` executes a generic one- or two-edge ordered subsequence, not an English mapping. Each object returns `Some(true)` with matching witness IDs, `Some(false)` with exact coverage ID, or `None`. Its numerical Boolean polarity only expresses whether transition destination is the queried site. Core/evaluation layers must preserve every raw model and all proof-pinned count assignments; `object_views` and `evaluate` are not standalone language answers. Aggregate possible count inference belongs in the factor core, not this physical layer.

A8 `evidence_ingest_batch` has a 128-operation atomic cap. Staging does not change it. Before exposing any A9z ingestion route, validate predicted record IDs and every typed payload against existing records, use the actual A8 batch validator, and if a larger measured world requires multiple coherent batches, treat partial persisted state as unknown (no partial authority). This stage deliberately does not implement that mutating API. Preserve all old A9x/A9y routes unchanged. For explicit correction use A8 `evidence_apply` with `op=correct`, old record ID, replacement Observation with distinct artifact bytes/hash, new Artifact, reason, and same source/event. A typed negative transition replacement can revoke a previously positive witness; a certificate touching it must be reissued against exact active witnesses. Do not equate complete finite simulator clock coverage with real continuous-world coverage.

## Reproduction

Run from repository root with the pinned Rust toolchain/dependencies:

```sh
cargo test --locked --manifest-path Idea-app/a9z-staging/evidence/Cargo.toml --lib
```

`src/lib.rs` tests use pure actual A8 Ledger records and a mock immutable artifact resolver (not live Grafeo). They check same-point-sample indistinguishability, witness-positive/coverage-negative, exact half-open boundaries, out-of-scope events, complete signature reconstruction, same-label corrections, revoked transition, historical reproject and split correction refusal, missing class membership, distinct source provenance, event/artifact/extent mismatch, duplicate and competing evidence, and passage nonpromotion. An exhaustive 19,683 five-tick partial assignment comparison checks the binary-state DP against independently enumerated compatible trajectories including contradictions. A second 16,384 valid partial fixture test passes actual A8 wire records through the projection. All 1,920 complete-log five-tick interval/program outcomes independently match the full trace interpretation with positive witness or negative coverage provenance. No external data or human claims. The `TEST-RESULTS.json` file is the isolated run aggregate (15/15 passed), not canonical Store verification.
