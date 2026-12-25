# A9p read-only count feasibility certificate

## Purpose and strict boundary

This module (`Rust-Research/src/idea/a9p_count_feasibility.rs`) computes exact
finite distinguishability of the **actual current surviving behavior classes**
of an existing A9n Nat inquiry. It uses the existing append-only history,
catalog and grounded-link integrity replay through the minimal read-only
`nat_count_feasibility_snapshot` accessor. It independently re-executes each
surviving canonical AST over the entire declared count domain and checks the
content ID and full truth vector. It does not interpret numerals, decode
unseen human labels, access corpus files, append observations or policies,
activate a program, weaken the ordinary source rules or establish human meaning.
Historical replay supplies the existing version space and evidence-gate summary,
not raw annotation content in the certificate. No target family, label or guessed
count enters selection. The finite interpretation remains bounded at M=1..24.

## Exact read-only API

`nat_count_feasibility(&self,id:&str,request:Value)->Res<Value>`

`nat_count_feasibility_verify(&self,id:&str,request:Value,receipt:Value)->Res<Value>`

CLI routes (root integration): `nat-count-feasibility ID REQUEST_JSON`,
`nat-count-feasibility-verify ID REQUEST_JSON RECEIPT_JSON`. Protocol routes
use the same names, `id`, `request`, and optionally `receipt`.

Two strict mutually exclusive request modes:

1. **Authored conditional** (only standalone authored Nat inquiry):

   `{mode:"authored_conditional", acquisition_groups:[{artifact_sha256,
   group_sha256,count}], reserve_groups:[{artifact_sha256,group_sha256}]}`.

   The caller declares an ephemeral typed count pool; there is no claim of
   bank-authenticated counts, scene completeness, independent human data or
   source authentication. One count and one row per distinct group. Duplicate,
   consumed, reserved, reserved-human artifact and invalid groups/counts are
   blocked. No reserve count may be supplied. The total declared group budget
   is 36 and may not exceed existing remaining acquisition group budget. Mode
   forbidden on any actual grounded inquiry. This makes authored tests possible
   without a bypass to human evidence.

2. **Sealed-bank exact replay** (only an existing grounded inquiry with a
   previously committed, verified, label-blind acquisition/reserved bank):

   `{mode:"sealed_bank_replay", acquisition_projections:[
   {projection_request: <exact original scene projection request>,
   projection_receipt: <exact original complete conditional projection>}]}`.

   The engine replays the exact grounded bank and links, matches each supplied
   proof to the unused sealed **acquisition** row and unique group/source ID,
   checks exact artifact/license, row/group/sentence/scene/candidate/projection
   digests, exact construction/domain, exact original projection request, and
   invokes actual `nat_count_scene_verify`. The count is accepted only from
   the replayed complete typed member set; the bank's projection digest does
   **not** encode a count. No caller-supplied count field, target, annotation or
   outcome allowed. A reserve, consumed, unsealed, duplicate, malformed or
   mismatched proof is refused before its scene replay. A bank with unused but
   unprovided rows receives an explicit *partial scoped certificate*, never a
   claim that the full bank lacks a particular count. An empty proof array is a
   complete availability certificate only when the verified bank has no unused
   acquisition rows. The reserve partition remains unchanged; only its distinct
   group count and group-set digest are emitted, never its counts, scenes or
   annotations. Source identity and actual human interpretation remain caller-
   attested even when projection hash replay passes.

Request fields are strict; unknown fields including `truth`, `label` or numeric
target hints are rejected. Runtime `MAX_GROUPS=36`, finite max count24, max
whole request JSON10MiB, max combined bytes per projection request/receipt256KiB.
The caller enforces elapsed-time timeout; replay of 18 or more actual registered
source projections can be expensive. Partial proof lists are allowed but only
relative to the supplied subset. The module does not access any source archive,
seal a new bank, reserve groups or initiate observations itself.

## Mathematical certificate

Let H be the distinct surviving full-domain truth tables over n=0..M (already
quotiented by the actual acquire catalog). Let C be the sorted set of distinct
verified or explicitly conditionally supplied counts in **unused acquisition
groups only**. Partition H by `h|C`. Each class has the exact signature-vector,
ordered behavior IDs and content ID. A class of size >1 has at least one pair
which is indistinguishable regardless of further consistent measurements at
counts in C. For such a pair, their full tables differ at a count outside C;
the verifier constructs that exact missing-count witness and independently
executes both ASTs to prove opposite *program predictions*, not a human label.

Every available count is ranked by `min(#true,#false)` over actual survivors
(worst-case behavior elimination), tie by lower count, matching the existing
Nat selector. Missing counts that separate at least one indistinguishable class
are ranked by the same maximin, then the number of within-class pairs split,
then count. Return one concrete witness pair for each non-singleton class and
the top-ranked selected missing witness, including exact ASTs, truth vectors,
permitted count set and independent comparison. `witness_sha256` is the hash
of that witness before its own digest field; the full `certificate_sha256`
similarly binds the complete certificate. A downstream synthetic intervention
generator may receive this digest and missing count only after exact replay,
as mathematical provenance, never as evidence of human truth or permission to
consume an annotation. For partial availability, a missing count is missing
only in the supplied subset, not known absent from the whole sealed bank.

The count classes distinguish three different questions:

* **All** surviving behaviors distinguishable under available count vectors
  (every class singleton) versus **some** true-program possibilities uniquely
  identifiable (at least one singleton class) versus **none** distinguished
  (one non-singleton class). A non-singleton class is an impossibility witness
  only conditional on that class containing the intended behavior. If some
  singleton classes exist, the actual unseen labels might still identify one.
* Distinct groups and finite group/event budget. Since each permitted group
  represents exactly one preselected row/count, one group for each distinct
  count exists. Measuring every distinct available count is possible under
  both budgets only if the number of distinct counts fits those budgets. This
  is a mathematical availability condition, not a guarantee of returned or
  consistent labels. Current reserved confirmation data is never borrowed.
* Evidence-support gates, separate from mathematical uniqueness: known true
  and false outcomes, known count-zero witness, at least three distinct known
  groups and no contradiction. An unknown consumes its group but supplies no
  outcome. A singleton constant false (all negative) can be mathematically
  identified and still fail the positive-outcome gate. Available zero witness,
  maximum possible additional distinct groups and whether any current program
  predicts both needed outcomes under available counts are *possibilities*,
  not observed evidence. No human binding or reserved confirmation is inferred.

Exact verification replays the same current inquiry, request, availability
proofs and certificate; stale history, altered rows/pool, changed witness,
forged counts or altered receipt is rejected. Successful status
`verified_exact_read_only_count_feasibility_certificate` states no measurement,
activation, bank mutation, new source label access or human meaning. A certificate
is not an active selection or permission to issue a source query.

## Authored controls (no corpus or human labels)

The invented max24 Nat program acquisition examples use one opaque authored
inquiry with counts 7→true, 0→false, 8→false. The mathematically expected current
version space sizes are **73→26→8→1**. After two fictional observations, the
available count8 distinguishes one singleton and one ambiguous class; the
certificate retains a concrete pair indistinguishable within the still-available
count pool. After the third unique result, it still does not activate anything.
Additional controls cover all-negative incomplete ambiguity and mathematical
singleton constant false (support gate withheld), duplicate/consumed/reserve
group rejection, reserved NLP artifact rejection, unknown label-field injection,
wrong mode, partial certificate scope, independently detected table forgery,
stale certificate replay, exact cold physical graph equality.

All these are **authored count-label examples** and included in a private
development target/exposure delta; they are not a new heldout population or
proof of human operator semantics. Actual root-owned human-source bank smoke
must be reported separately, using exact private prior projection proofs only,
never inspecting the reserved label partition. No new corpus or independent
gate population was opened by this source development.
