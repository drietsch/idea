# A9o scope guard: whole-scene cardinality is not per-box cardinality

This is an authored development diagnostic, not independent human language evidence. The six cases have three boxes of four objects (12 total); object IDs and attribute membership are complete. The independently computed four candidate controllers are not assigned to English words.

| Matching objects in boxes | Whole scene = 2 | Some box = 2 | Some box ≥ 2 | Maximum box count = 2 |
|---|---:|---:|---:|---:|
| 1, 1, 0 | T | F | F | F |
| 2, 0, 0 | T | T | T | T |
| 1, 1, 1 | F | F | F | F |
| 2, 1, 0 | F | T | T | T |
| 3, 0, 0 | F | F | T | F |
| 3, 2, 0 | F | T | T | F |

Cases 1 and 2 have identical global cardinality but opposite box-relative outcomes. A finite function of total count alone cannot learn both labels. A true “some box” behavior requires independent box-level membership followed by an outer quantifier; a maximum shortcut is also insufficient (case 6). No box IDs are treated as independently observed human measurement groups.

Actual old A9n CLI test against frozen binary SHA `eb34c02b73fcdf1077b41e3b8aa63b51bbc403cc7b77eba1c28048f5c4f53d2a`: appended two conflicting same-count observations as separate authored presentation groups. Zero remaining candidates, activation refused, six explicit unknown outputs and exact refusal receipts verified; wrong-world replay rejected. Three records total (inquiry + two measurements), cold logical and physical file unchanged across read-only checks. Independently checked all six label vectors and all box permutations. No corpus row or human label read. A scope-specific raw-language refusal is a separate subsequent test, not implied by this typed test.

Reproduce: `python Idea-app/a9n-staging/nat_count_scope_guard.py <binary> Idea-app/a9n-staging/authored-scope-guard.json <fresh-output-dir>`.
