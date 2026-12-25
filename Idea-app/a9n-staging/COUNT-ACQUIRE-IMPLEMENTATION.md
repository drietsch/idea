# A9n opaque bounded Nat acquisition — typed operational core

New isolated Rust module `Rust-Research/src/idea/a9n_count_acquire.rs`.
This is the operational N1 layer of the A9n plan; it does not parse English
numerals, perform scene projection, load a dataset, establish a human-language
binding or activate such a binding. The source count domain receipt, complete
typed membership and source interpretation are caller-attested, not authenticated
by the engine. A future raw-language bridge must independently verify them and
require a separately predeclared held-back confirmation group.

## Finite grammar and receipts

Declared maximum `M` must be 1–24, scope `whole_scene`, mathematical domain
0..M (zero is admitted). Enumerate all constants k=0..M uniformly, exact
Eq/Lt/Le/Gt/Ge plus two Boolean constants, exactly `5*(M+1)+2` supplied ASTs.
Independent direct natural comparison and finite allowed-set evaluation agree
at every domain point for every AST. Exact finite truth vectors quotient the
catalog; representatives are ordered by AST size then exact JSON serialization,
not surface spelling or partial evidence. At M=24 there are 127 generated ASTs
and 73 distinct finite behaviors. Receipt pins grammar/domain/catalog/all-AST
hash and canonical representative. No extrapolation to M+1 or interval,
approximation, higher-order, composition or unbounded equivalence claim.

The exact opaque symbol bytes are SHA-256 hashed, never mapped to a Nat or given
to the finite catalog. The domain receipt hash is caller-declared. Complete
object ID and selected member sets are disjointness/uniqueness/subset checked;
count derived solely from `members.len()`. Whole complete object list must fit
M, even if matching subset would fit. No caller-supplied count field, hidden
label in projection, truncation or padding. Stable source identity is caller-
declared; group and row uniqueness is keyed on source artifact plus row/group
digests independent of the declared ID. Unknown measurements consume that
source group but do not constrain hypotheses or count as known support.

The label-blind `next` helper receives only available count values and exact
current version space, maximizing worst-case distinct behavior elimination,
tie by lower count. No observation label or target family is passed in. The
query is advisory for the future label custodian; `observe` consumes passive
explicitly attested count memberships, not a claim that an active experiment
was actually answered. No finite policy activates without exactly one full-
domain behavior class, both observed Boolean outcomes, zero-count known
measurement, >=3 distinct known presentation groups, and no contradictory
counts. Constant one-outcome programs are withheld even if unique. Maximum
36 distinct source groups and 96 append-only measurements including corrections.

## Store APIs (Rust, root CLI/protocol integration)

* `nat_count_catalog(max_count)` independent exact finite catalog receipt.
* `nat_count_start(id,{opaque_symbol,max_count,scope:"whole_scene",declared_domain_receipt_sha256,persist_inquiry:true})`.
* `nat_count_status(id)` cold replay valid root, exact chain, historical policy
  receipts, current remaining classes and evidence-support gates. Always states
  `human_binding_confirmation_required:true`.
* `nat_count_next(id,{available_counts:[...]})` deterministic label-blind
  distinguishing count or abstention, selected maximin partition and exact
  selection hash. Does not fabricate or request any corpus measurement.
* `nat_count_observe(id,feedback)` passive measurement; feedback includes
  `measurement_id,world,truth,source,persist_measurement:true`. `truth` must be
  explicitly true, false or null. `world={scope:"whole_scene",complete_ids,
  members,complete_membership:true}`. `source={source_id,source_kind,
  artifact_sha256,license_sha256,row_sha256,group_sha256,scene_sha256,
  projection_sha256,annotation_sha256,complete_world_attested:true,
  interpretation_attested:true}` with source kind `authored_development_control`
  or `caller_attested_grounded_count_observation`. Exact unknown fields rejected.
* `nat_count_challenge(id,feedback)` explicit correction only; add
  `supersedes_measurement_id`, same exact source row/group/scene/projection and
  complete membership. New independent counterexamples are passive `observe`.
  Append-only graph links to prior history and exact superseded ordinal.
* `nat_count_activate(id)` content-addressed current policy with exact history
  tip link and full-domain finite certificate. Any later observation, unknown,
  or correction changes exact history hash and leaves old policy historical.
* `nat_count_apply(id,world)` only current replayed finite policy; exact world
  request hash, normalized membership hash, count, candidate and verified
  domain. Explicit refusal for invalid/incomplete or out-of-domain membership,
  or absent/stale policy. Refusal answer null, not false.
* `nat_count_verify(id,world,receipt)` exact current replay, independent table
  and AST match on predictions, separate exact refusal receipt status; stale
  or forged receipts rejected.

Catalog and acquisition operate only on typed Nat counts and declared local
membership predicates. No raw text, raw scene, human label or source rows were
read or persisted by this development task. Caller attestations cannot prove
actual corpus row identity or truth. For a future actual source workflow, N0
projection receipts and a separate source custodian must verify and bind each
source row/group/scene and original annotation before feedback; enforce the
prospective held-back confirmation and independent English gate separately.

## Authored tests

Authored opaque symbols `opaque-zeta`, `opaque-77`, independent toy target count
5 in declared complete count domain 0..12, observations at 0/4/5/6 (plus one
unknown count3), explicit contradictory count5 then correction. These are
supplied authored operational observations only, not a human numeral mapping.
Tests additionally cover all exact catalogs for maxima 1–24, deterministic
label-blind selection under ordering/duplicate available-count variation, group
laundering through a different caller source ID, stale policy/receipt, bounds,
missing membership, unknown fields, exact refusal replay and cold file replay.
