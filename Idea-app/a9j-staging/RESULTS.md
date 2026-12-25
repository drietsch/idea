# A9j — verified bounded procedural invention (authored development)

The A9j engine now constructs typed executable programs from a finite compositional AST grammar, rather than selecting one of A9h's six named quantifier candidates. It learns from observed operational Boolean outcomes for an opaque symbol. This is a **controlled authored development result**, not an independent benchmark, arbitrary program synthesis, human English understanding, or unbounded mathematical equivalence.

## Frozen implementation and complete finite catalog

- Source: `Rust-Research/src/idea/a9_procedural_invent.rs`, SHA-256 `f0b201beedd5d198621c1f216a5afaebf1fa33b9d3663e10eba82927eb2df883`.
- Root-pinned standalone integrated CLI binary SHA-256 `0c605acfd837cb86da72ab94ff751f7f4b66bb61d5c2030682598747d271e9e8`.
- Cargo `--locked` targeted tests: **5/5 passed** (130 filtered), 6.11 s test runtime after build.
- Frozen grammar SHA-256 `488ae63b35a416831c46fe23e02f4b9f7f7013a2c37a2c34d4e727d234dc03c7`.
- Complete 340-world pool SHA-256 `65b4c3c8095be5b2e2d4c0ac43c5e4cfb72879274fa95373abdefaffcf31de65`; independently verified 69 membership symmetry signatures.
- Complete generated catalog SHA-256 **`62b461f432fc01af85f8fd1a2f93855e0f5948f144ea88d424fcca69f3108ac9`**; exact literal equivalence receipt hash `d9982ba8d91565664edc79df971fef912478ea5ba4f6fb1e7b7c4674c892a3e2`.

The independent Python feasibility preflight established the exact finite counts before implementation testing: 15 set terms, 18 natural-number terms, 450 atoms, all 900 literal ASTs independently evaluated and quotient-checked into 182 literal finite behaviors; all 32,942 distinct-pair representative conjunction/disjunction compositions generated. Exact independently checked total: **33,842 generated forms, 17,496 distinct finite behavior classes**, maximum actual representative 21 AST nodes/depth 6. The grammar is expressly the finite two-literal grammar, not arbitrary recursive ASTs.

Completeness is finite **behavioral** completeness: all literal syntax forms evaluated and independently grouped only when their outputs agree on all 340 worlds; pure Boolean substitution covers every equivalent compound pair. No truncated catalog is activated. Actual work: 4,847,040 combined literal interpreter AST-node steps, 306,000 literal signature checks, 11,200,280 independent composition Boolean checks and 197,652 learner bitset composition word operations, below declared bounds. A separate Python direct reconstruction reproduced the exact catalog/class/member-hash fingerprint.

## Authored operational target controls

The first active partition of the complete behavior space is **8,748 vs 8,748** (1,207,224 candidate/signature partition probes). Its worst-case elimination is conditional on a resolved Boolean outcome. Unknown feedback eliminates nothing and consumes its accounted attention budget. Complete partition selection is withheld if the remaining budget cannot score every available signature representative.

All ten opaque target controllers were acquired without giving the learner their target AST or intended program. Each acquired representative was independently replayed across every one of the 340 declared operational worlds against the controller: **3,400/3,400 controlled regression predictions passed**, not held-out predictions.

| Authored controller (measurement source only) | Measurements | Complete partition probes | Acquired AST nodes | Composite |
|---|---:|---:|---:|---|
| all_pass | 20 | 2,338,100 | 6 | no |
| any_pass | 22 | 2,348,228 | 6 | no |
| no_overlap | 22 | 2,348,228 | 6 | no |
| has_failed_member | 20 | 2,338,100 | 6 | no |
| all_nonempty | 14 | 2,359,656 | 11 | yes |
| exactly_one_pass | 19 | 2,367,658 | 6 | no |
| mixed_required | 14 | 2,335,703 | 13 | yes |
| two_pass_and_failure | 15 | 2,339,511 | 13 | yes |
| both_overlap_and_external_scope | 14 | 2,358,350 | 13 | yes |
| one_or_no_failure | 14 | 2,333,807 | 13 | yes |

The last four have finite-domain behaviors distinct from all six supplied A9h families, and none is equivalent to a single literal in the frozen grammar. Their actual acquired representative ASTs genuinely use Boolean composition. This establishes procedural construction inside the supplied grammar rather than lookup of a fixed family; it does not demonstrate creation of new primitives or broad program-space invention.

## Standalone actual CLI, evidence and persistence

`procedural_smoke.py` executed through the integrated IDEA serve entry point on a fresh isolated database. For the opaque `opaque-composed-shift` controller, after 15 active/confirmation labels, the acquired AST was:

```text
and(
  greater_than(cardinality(intersection(R,S)), 1),
  greater_than(cardinality(difference(R,S)), 0)
)
```

In other words, at least two restrictor members are in the scope and at least one restrictor member is outside it. This was not provided as a target AST. Representative SHA-256 `c9599a49fc6c760f889c932d6c28842f4442ca592b15f2dfbc2e7f884c6245fc`; finite behavior ID `b-6ea291d6acda3c5385e54aa38302b8e885c7c3b4194e8a0458636c9d2baf0bfc`, 13 nodes/depth 5. Separate Python direct typed AST interpretation reconstructed the exact representative serialization and behavior hash on all 340 worlds; two distinct active witness ASTs were similarly independently behavior-verified (680 finite values), and the concrete distinguishing world was checked. Four actual size-four application receipts and four exact cold replays passed.

A new opposing operational observation invalidated the sole previously learned behavior. Explicit correction preserved the historical counterexample, and reactivation required a new policy. The same-world unknown and contradiction cases withheld execution; two more corrections explicitly reactivated later versions. Incomplete membership and world size outside 1–4 were withheld. Forged and obsolete receipts were rejected. All four policy versions (0 through 3) and historical values remained inspectable.

The fresh disposable database went from zero records to 17 acquisition records (1 root, 15 observations, 1 policy), then 26 after six append-only challenge/correction observations and three later policies. Both read-only cold cycles preserved graph logical and physical fingerprints exactly. Final disposable graph logical SHA-256 `a2cde1c82a95b67fd8796cf07932e79081a68f8260ea3460dd414ea63d9e83d6`, physical SHA-256 `a40b5316ca02246918f6b2db72cfbc5438bb09dd55d6cfd93d8733241d2bb9ca`. Actual standalone smoke runtime 15.304 s including graph/protocol work; not a throughput benchmark.

## Independent provenance audit

Separate source-only `procedural_provenance_audit.py` independently reconstructed all 900 literal ASTs, all 32,942 representative composite forms, exact literal class membership and representative hashes, all 17,496 finite behaviors and the complete catalog hash. It then read only the new authored inquiry namespace and independently replayed all 26 records: 1 inquiry, 21 immutable observations, 15 exact maximin/confirmation selections and independent simulator labels, 3 same-world supersession links, and 4 historical activation-prefix/program/hash receipts. Final state was active, with logical and physical graph fingerprints unchanged. Runtime 9.657 s.

## Limits, isolation and next work

The authored preflight, unit controls and standalone smoke are **exposed development**, not a blinded test. The private exposure archive separates the known finite hypothesis catalog/domain inputs from the ten actually observed target behavior IDs and controller lineages, and hashes 3,400 controlled regression labels. Active witness candidate IDs are catalog possibilities, not independently observed target-controller truth labels. A prospective independent gate must exclude development target behavior signatures and generator lineage, not incorrectly exclude the entire known candidate catalog; otherwise no expressible blind case could remain.

An application outside the verified complete size-1–4 domain must abstain. Closed grammar/domain attestation is an assumption, and the simulator provides authored operational feedback, not human language truth. The existing A9e and A9h code is unchanged by this module. The separate grounded operator binding must use exact linked raw syntax and separately attested evidence, never profile names or the program proof alone to claim English semantics.

Reusable named definition promotion, inter-task library reuse and its measured benefit remain a separate future phase, not demonstrated here. Keep new compositional primitives, library search efficiency and grounded semantic acquisition independently tested. No external corpus or held-out evaluation content was accessed to produce these results.
