# A9z R1 second audit remediation and independent prefix results

R1 used the original frozen candidate and source, with the separate
import-only wrapper. It completed all six fixed finite streams and their 24
actual grounded observations and clean cold replay. It then ran all 34 static
controls and the first dynamic witness/coverage revision controls. The
driver halted while independently checking the *correctly returned* revised
null answer at RPC 1326. No candidate change is authorized by this audit.

## Exact isolated verifier defect

At `dynamic_evidence_controls` line 317 (and the analogous later call at
line 333), the driver passed a direct JSON `Value` response from
`a9z-scene` to `audit_physical`. Rust serializes a typed evidence struct
in declaration order when hashing it. Its JSON `Value` API map serializes
key-sorted order, and Python's `json.loads` preserves that order. The
existing `binding_inventory` uses `sha_struct` over exactly the
manifest's first evidence reference and the alias anchor, so passing a
key-sorted API dictionary miscomputes its alias evidence IDs. It is not a
semantic/evidence disagreement. The driver's original `compare_actual_scene`
had already verified unordered JSON value equality to an independently
reconstructed typed projection; that projection's declaration-order
structure must be retained for later byte-exact serde hashes. Returning
that independently equal projection (rather than the key-sorted raw
dictionary) leaves all checks, observations, candidate and evaluation
denominator unchanged.

## Independent exact recorded correction

The offline `check_r1_revocation.py` reconstructs accepted A8 mutations
from the actual transcript and independently projects every relevant
revision. It verifies all actual scoped receipts through sequence 1326:

- Revision 9: identical samples alone, answer unknown.
- Revision 11: explicit witnesses leave at 12 and return at 17, answer true.
- RPC 1324: accepted explicit same-event/source correction supersedes record
  9 (positive leave) with record 11 (exact negative leave) and lineage 12.
  Current revision 13, scene SHA
  `2490a5c13b1b26cc83e17f8eda251a2d5453dabb567f8c48b0205e70e4960d54`.
- RPC 1326: one witnessed return remains, no complete interval coverage.
  All four raw interpretations independently produce member unknown,
  possible counts [0,1], operator outcomes [false,true] and null aggregate.
  Scope receipt SHA
  `e660a4cbbe2d29b2c6216d14813cca3ceeb2d07913a78361512ab31900b2a17c`.

The exact erroneous sorted-key alias hashes and correct typed alias hashes
are recorded in `graph-tools/a9z-root/R1-REVOCATION-INDEPENDENT-AUDIT.json`.
The original unchanged frozen physical audit demonstrably fails on the raw
sorted response and passes all checks on the independently equal typed scene.
This is a second audit-only transport/serialization problem, not an actual
semantic defect. The original R1 RPC log remains unchanged (SHA
`3e598c42b7c25231b4f4193b2824d68a3bda5e1bd59cd28a7c99f734adc1bfc9`).

## R1 complete independent prefix audit

Run:

```sh
python3 -B Idea-app/a9z-audit-remediation/check_r1_revocation.py \
  graph-tools/a9z-root/actual-r1
python3 -B Idea-app/a9z-audit-remediation/check_r1_prefix.py \
  graph-tools/a9z-root/actual-r1
```

The second checker uses the separately staged independent interval
evidence/source/core/stream verifier, not the failed driver. It checks all
1,327 recorded successful/refused main RPCs, all fourteen frozen Python file
hashes, prior exact A9y source replay and three actual point-scene source
reads, three selected teaching labels, 24 initial raw hypotheses and four
retained identities, the full rolling receipt chains across 4,284,720
finite signatures (all exact), all 24 fixed actual independently grounded
scenes (all correct), 24/24 exact clean cold replays, all 34 recorded static
controls, preactivation refusal, actual stale old receipt rejections at
1319 and 1323, and the typed current dynamic revision at 1326. Output
SHA `38fa1debf122c24172997402a80e0b008ae179408faf50f1a0e1d23929484805`.
Remaining dynamic, teacher revision, locked stream controls and stale
dependency branches were not executed in R1; **full actual gate false**.

## Frozen offline post-auditor gaps

The frozen standalone `integration/postaudit.py` already reprojects
current corrected evidence with independently typed objects (so the direct
driver key-order issue is not present). However, it has no successful
`a9x-scene` handler for actual prior-source scene reads at RPCs 2–4, and no
successful `evidence-view` handler for later artifact hash rejection
atomicity controls. It would also skip failed stale/tampered verify requests
and stream controls (except malformed scene projection), rather than
independently distinguishing exact refusal cases. Later unchanged-driver
controls must be compared separately with actual logs; a new supplemental
auditor can implement those checks without changing the frozen auditor or
candidate. Do not waive these controls. The interrupted R1 graph must not be
blindly retried after already appended dynamic corrections.

No checker opens any Store/database or changes original logs. All
conclusions concern authored simulated histories and the bounded declared
language/program domain, not unrestricted English or actual sensor truth.
