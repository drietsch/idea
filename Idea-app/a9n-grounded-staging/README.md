# A9n: caller-attested grounded count measurements

This bridge is an actual IDEA Store route, not a simulator trainer or English
numeral dictionary. Raw language first supplies a conditional syntax
candidate; the label-blind scene projector verifies complete indexed object
membership; only then does a separate caller-attested truth/null constrain
the existing opaque finite Nat catalog. The acquired candidate remains
provisional, bounded to the supplied complete whole-scene count domain
0..24. There is no human semantics confirmation route here.

## API (all JSON envelopes reject unknown fields)

CLI `nat-count-grounded-start ID SPEC_JSON`; stdio
`{op:"nat-count-grounded-start",id,spec}`.

- Spec: `projection_request,projection_receipt,row_id,presentation_group_id,
  source_domain_receipt_sha256,persist_inquiry:true`.
- Human-kind additionally REQUIRES three fields `eligible_manifest_sha256,
  bank,bank_sha256`. Authored controls may omit all three; partial seals are
  refused. The bank array is sorted ascending by `row_sha256`, strictly
  unique rows and presentation groups, 2..36 total rows, at least one
  `acquisition` row and one `reserved_confirmation` row. Every row exactly
  specifies `row_sha256,group_sha256,sentence_sha256,scene_sha256,candidate_id,
  construction_id,projection_sha256,syntax_projection_sha256,
  source_custodian_receipt_sha256,partition`. No truth, raw text, objects,
  or target count in this bank. SHA-256 of UTF-8 compact canonical JSON
  (sorted object keys, no insignificant whitespace) of the row array is
  `bank_sha256`. The external manifest digest is NOT independently
  authenticated by runtime. Start's replayed projection must be exactly an
  acquisition row. Reserved rows are never admitted by acquisition.
- Human inquiry ID is `natg-<binding_sha256>`. Binding digest is SHA-256 of
  canonical object `{construction_id,scope:"whole_scene",
  membership_contract:"nlvr_literal_shape_color_v1",max_count:24,
  supplied_domain_sha256,source_domain_receipt_sha256,source_id,source_kind,
  artifact_sha256,license_sha256}`. Here `supplied_domain_sha256` comes from
  `projection_receipt.domain_receipt.domain_sha256`. For human source, the
  source-domain digest must equal the pinned label-blind metadata summary
  SHA, separate from the mathematical finite-domain receipt. ID never
  contains caller raw source row/group identifiers. Exact same binding
  cannot be opened a second time under another ID.
- The start root and the exact existing opaque Nat root are appended
  atomically in one Store append. Only digests and bounded source collection
  provenance persist in the link root.

CLI `nat-count-grounded-observe ID REQUEST_JSON`; stdio
`{op:"nat-count-grounded-observe",id,request}`.

- Request: `measurement_id,projection_request,projection_receipt,row_id,
  presentation_group_id,annotation_receipt,annotation_receipt_sha256,
  persist_measurement:true`. Human ID must equal `natm-<row_sha256>`.
- Annotation exact fields: `source_id,source_kind,artifact_sha256,
  license_sha256,row_sha256,group_sha256,scene_sha256,projection_sha256,
  syntax_projection_sha256,sentence_sha256,candidate_id,construction_id,
  source_custodian_receipt_sha256,source_domain_receipt_sha256,
  annotation_custodian_receipt_sha256,truth,attestation`. Attestation
  exact string `caller_attested_grounded_count_annotation_v1`. Explicit
  `truth` must be true/false/null (missing rejected). Seal
  `annotation_receipt_sha256` is SHA-256 canonical packet JSON including
  truth. Source-custodian digest is exact request's source attestation;
  annotation-custodian digest must be distinct and is independently
  supplied by caller. Changing truth without resealing fails; runtime
  does not authenticate a caller who maliciously resupplies/rehashes a
  false label. 
- Replays actual source-pinned syntax and independent complete scene
  membership; compares candidate, construction, source lineage, domain,
  raw row/group SHA hashes, exact full projection receipt and separate
  syntax projection SHA. Human measurements must exactly match a
  presealed acquisition bank row; no reserved confirmation release is
  allowed. The core Nat measurement and separate provenance record commit
  in one atomic append, exactly two records. No separate partial write.
- Response `status:grounded_measurement_recorded` contains immutable
  `measurement_receipt` and informational then-current `nat_status`.
  Only the immutable subreceipt is suitable for historical verification.
  Link record includes no duplicate truth or raw world/sentence/group ID.
  Boolean/null and complete typed membership world reside only in existing
  Nat core measurement. Duplicate source artifact+row, any raw
  presentation-group digest within inquiry, reused measurement ID, or
  reused annotation-custodian digest is refused.

CLI `nat-count-grounded-status ID`; stdio
`{op:"nat-count-grounded-status",id}`.

- Reconstructs immutable root, bank, every linked measurement chain and
  exact core record digest, source annotation packet seal (using the
  already committed core truth), catalog version-space and any activated
  finite policy on cold load. Does not replay original external input.
  Generic Nat core operations invoke this linked-record integrity check.
- Standalone generic Nat start cannot claim human reserved inquiry prefix
  or domain receipt. Standalone direct generic writes and cold core replay
  reject human-kind records and the reserved NLVR source/artifact/license
  even if mislabeled authored. Generic feedback/correction refuses grounded
  roots. Authored-only correction semantics remain unchanged (no linked
  grounded correction API yet).

CLI `nat-count-grounded-verify ID REQUEST_JSON RECEIPT_JSON`; stdio
`{op:"nat-count-grounded-verify",id,request,receipt}`.

- `receipt` is **only** the exact `measurement_receipt` subobject, never
  the whole observation response or current informational Nat status.
  Historical receipt SHA is canonical JSON with digest field omitted.
  Exact equality rejects injected extra fields or forged status.
- Replays typed core history and original supplied raw projection and
  annotation request, reconstructs exact historical link and receipt.
  Result `verified_exact_historical_grounded_measurement_receipt`
  attests only this linkage and replay. No source identity/label
  authentication or acquired human meaning; explicitly
  `informational_nat_status_verified:false`.

Activation through existing Nat API still requires unique full finite
behavior, both truth labels, zero witness, three known groups, no
contradiction. Null measurements add no truth constraints. All grounded
results preserve `human_binding_confirmation_required:true`,
`human_semantics_acquired:false`, and `world_commitment:false`.
Human source labels require a separate independently authorized release and
confirmation protocol outside this implementation. The sealed bank and
attestation digests carry provenance and holdback policy within IDEA; they
are not cryptographic proof that external provenance or labels are true.

## Development only

`authored-fixture.json` contains invented structured scenes and synthetic
labels; no corpus rows. `smoke_authored.py` invokes actual protocol routes
on a disposable copy of a registered development DB with acquired syntax,
including exact historical subreceipt replay after cold reopen. All raw
source data and output receipts stay private. Native tests include
standalone human-source bypass rejection and digest-only synthetic bank
partition/identity adversarial checks. No independent corpus or labels were
used in implementing these routes. The separately frozen data custodian,
not this module or development fixture, controls future actual human
acquisition.

## Verified authored outcome (final integrated runtime)

On the exact final Rust application binary
`e8646c8b79edf40869405bf2d4158aca79c5dfd4693651c60b00e55becfe8955`,
the registered acquired syntax prior proposed exactly one bounded,
conditional candidate for the existing authored sentence. The actual
label-blind scene projector checked invented complete scene membership;
no numeral interpretation or target program entered acquisition.

- Native focused tests: 3/3 linked-measurement tests, 4/4 original and new
  standalone core tests, including malformed annotation/null, exact
  bank partition/ID, generic human-source bypass and cold forged-record
  refusal, atomic append, source digest replay, and existing authored
  correction behavior.
- Standard actual stdio smoke: 5 linked authored observations (4 known,
  1 null), 10 core/link records, 2 root records and 1 activation record
  (5703 → 5716). Remaining finite behaviors 48 → 46 → 2 → 1 → 1.
  The unique provisional program was equality to 2 on the supplied 0..24
  domain, learned from the invented labels, not supplied by syntax.
  Exact historical source/annotation subreceipt replay, malformed receipt,
  duplicate, direct-feedback refusal and cold status passed; all 16
  non-lock DB files and the logical graph audit remained unchanged across
  read-only replay.
- Sealed-bank actual stdio smoke: 5 authored rows (4 acquisition, 1 held
  reserved), forged seal/order and reserved-first-start refused before
  mutation, held reserve measurement refused both before and after
  activation, 4/4 historical receipt replays, +11 records (5703 → 5714).
  All 16 non-lock DB files and logical audit remained unchanged across
  read-only replay. First partial run passed acquisition and activation
  but stopped at a Python harness argument-shadowing error before final
  audit; corrected harness on a fresh copy reproduced syntax, root, linked
  status and activation byte-for-byte and completed all checks.
  Both bank run logical graph audits were byte-identical; first four typed
  observations/provenance and Nat status matched the unbanked run exactly.

These are deliberately invented development controls, not evidence of
human annotation accuracy, confirmed English numerals or broad English
understanding. Human binding confirmation is still required; no world
commitment. All external-corpus custody and prospective human release
checks remain separate from this module and these tests.
