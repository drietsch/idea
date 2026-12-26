# A9s scope-neutral actual Store authored native results

**2026-12-26 01:01 UTC.** Root integrated the new scope-neutral module and CLI in the final candidate source and ran the complete native library test suite. Source unchanged from the durable pre-compile archive: Rust-Research/src/idea/a9s_scope_evidence.rs SHA acc5cada57e3663367b3a68fce5b9d684cd4e0ce6253324472b556d96df9031a.

- Complete integrated Cargo test typecheck passed: check-final-tests.log SHA f949f4b58c6cb7d6ac858c7e488418df371953c7e7dd6922bb066e45d7ed44c6.
- **246/246 total native library tests passed**, no failure/ignored; suite wall 20.49s after compilation. Root full native-final-lib.log SHA 57ce7302a0edc93658ed04977d3047993dc6e27d2068fa1ad7ecb8e33dcb9644.
- **5/5 actual scope-neutral Grafeo/A8 Store tests passed**, exact scope-only log extract NATIVE-SCOPE-TESTS.log SHA 39898e3bf25ee8d4913e4b12a0d57d14e8d35d6e9e18d2574ec54384af9d48b5. Test fixtures are authored synthetic packet observations on disposable stores, not external observations or human semantic data.

| Actual authored Store test | Verified mechanism |
|---|---|
| actual_store_scope_neutral_provenance_cold_exact_no_write | Real A8 source/packet artifact provenance, exact independent literal sets, present/hidden/absent distinction, box/group evidence, no semantic binding, unchanged ledger, tamper/refusal and cold exact replay |
| actual_store_scope_conflict_correction_and_stale_receipt | Current multiple active field observations conflict; preexisting A8 correction supersedes exact original witness, receipt invalidation after changed ledger |
| actual_store_missing_visibility_ambiguous_group_and_incomplete_inventory | Missing visibility and presence inventory stay unknown; distinct same-member group references remain ambiguous |
| actual_store_a9n_a9p_layout_identity_without_target_scope | Exact original A9n raw box-position and A9p flat-position identities, no fabricated target scope attestation, no flat-source box inference |
| actual_store_scope_packet_negative_no_truth_and_wrong_lineage_refusal | Negative packet occurrence refuses with no projection or answer; wrong registered source identity fails closed |

The tests validate durable real Store record/artifact lineage and replay, not independent source authenticity. A8 source authority, upstream source completeness and field interpretations are explicitly caller-attested. No scope/English answer was acquired, no independent corpus or old A9k cases were accessed. Actual source-only standalone R5 scope controller remains separate; no automatic binding into current target semantics. The exact final binary CLI author smoke is separately staged and requires root clearance; no claim of CLI success before its execution.
