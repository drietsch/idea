# Complete source-scene metadata audit (development only)

The already-exposed historical Cornell NLVR v1.0 TRAIN transport, pinned SHA-256 `4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2` and 10,434,205 bytes, was scanned after sealing the metadata-only source/protocol. Official source and CC-BY-4.0 metadata are pinned in the implementation. No sentence, final label, or validation value was decoded, no candidate selection or feedback occurred, and no new split was accessed.

All 12,410 distinct source IDs matched the exact prior complete registry (3,163 presentations, 80 directories); no presentation exceeded four records or straddled directories. All scene fields passed strict schema validation. Independent dedicated scene-column extraction reproduced every scene digest and all aggregate histograms.

| Domain | Declared structural bound | Observed exact TRAIN range |
|---|---:|---:|
| Boxes per complete scene | 3 | 3 |
| Objects per box | 0–8 | 1–8 |
| Total scene objects | 0–24 | 3–21 |
| Dimensions (`size`) | 10,20,30 | 10,20,30 |
| Coordinates (`x_loc`,`y_loc`) | 0 ≤ coordinate ≤ 100−size | 0–90, with bound satisfied |

Across all scenes, 124,005 indexed objects, 12,183 unique exact scene hashes, no duplicate exact object entry or duplicate coordinate pair within a box. Shapes: circle/square/triangle; colors: Black/Yellow/#0099ff. The observed domain does not redefine the declared complete domain. Use the complete bound 24, keep local positional identity and the three explicit box lists, and never truncate to a small Boolean catalog. Do not equate box-local existential cardinality with whole-scene cardinality. A future raw construction must independently attest exact scope, roles and membership; a scene projection is not a truth label.

Separate label-blind candidate eligibility is prospective only. It must be frozen with the final integrated candidate and exact selection grammar, include all preselected failures, and remain training-only development, not new independent evidence. The prior 0/12,410 intake remains unchanged. No labels have been opened.

Private aggregate metadata SHA `5ef1ef9c29fa1e92ca796f4bfe418d98d7b69b7debb237992ff5768b4da7e7df`; independent audit SHA `06fcc932faa46b859cf55d1ae273b6fbf162cd17f0ce6f3d2478fac2a0e5cc1d`.
