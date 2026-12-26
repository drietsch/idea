# A9w private complete contextual directory

Diagnostic only; no graph writes, no new corpus, and no new syntax admission. The 50,000-global-body A9v route remains blocked. The separate prospective A9w budget is defined in `Idea-app/a9w-application/RESOURCE-CONTRACT.md`.

The compact directory preserves every complete normalized contextual body from the exact previously exposed A9v source evidence, including contexts, incoming/outbound contexts, owner partition, support and every member hash. Full witness receipts remain separately pinned in the private A9v inventory; the compact directory does not flatten owner identity or collapse weak alternatives. Base bodies are deliberately not duplicated: the historical registered A9s base index is separately loaded and checked by the existing Rust Store machinery. The new offline independent auditor reconstructs the exact base index entry-set commitment and body/member/support identities, and validates all compact rows against the pinned producer and independent prior A9v source inventories and full source/decision denominator.

To construct privately, run:

```sh
python3 Idea-app/a9w-directory/build.py PRIVATE-FEASIBILITY-INVENTORY.json INDEPENDENT-SOURCE-INVENTORY.json PRIVATE-DENOMINATOR.json Idea-app/a9w-application/RESOURCE-CONTRACT.md PRIVATE-CONTEXT-DIRECTORY.json
python3 Idea-app/a9w-directory/audit.py PRIVATE-CONTEXT-DIRECTORY.json PRIVATE-FEASIBILITY-INVENTORY.json INDEPENDENT-SOURCE-INVENTORY.json PRIVATE-DENOMINATOR.json PRIVATE-TYPED-INDEX.json Idea-app/a9w-application/RESOURCE-CONTRACT.md
```

All input pins, current file identity/type/size/owner and owner-private modes are enforced, duplicate JSON keys are refused, the output is exclusive-created at 0600. The evidence artifacts are private, not GitHub assets. The output must match the independent audit before the actual application accepts its exact file pin; builder output alone is not authority.

## Aggregate verification
- All 19,900 contextual typed body IDs and 20,572 contextual member receipts checked, including owner contract and independently recomputed group/slot support.
- Exact 43,352 base bodies and 46,558 base members checked with their independent domain-separated, length-framed A9s entry-set commitment and support invariants. Base/context body and member inventories disjoint; no duplicated body/member and no partial set: total 63,252 bodies and 67,130 witnesses.
- All 12,544 source blocks and all 98,962 decisions checked against independently replayed denominator; 109 reusable contextual bodies and 333 reusable contextual witnesses. Weak bodies retained.
- Compact directory file 63,202,431 bytes; construction peak RSS 1,252,220 KiB, independent audit peak RSS 1,390,692 KiB; 427,226,806 combined evidence bytes and 241,888 complete validation accounting operations under prospective 1 GiB/2,000,000 ceilings; both isolated Python processes were under the 2 GiB RSS target.
- Initial audit exhausted no source search and reported incorrect base entry-set digest domain (plain JSON hash rather than existing A9s domain-separated, framed hash). Corrected to the actual existing A9s framing, preserving initial log/code; complete audit independently passed. No source body or witness denominator, cap, or directory bytes changed.
- These are full-source identity/accounting and compact-directory verification results, not a relevance query certificate, placement proof, fresh human English evidence, or semantic learning result.
- Disposable omitted-body attack: the independently verified directory clone had one complete entry removed; the auditor refused at exact body-set completeness (exit 1), original SHA unchanged. No runtime catalogue or shell file replaced. The source-only `negative_controls.py` reproduces this test.
