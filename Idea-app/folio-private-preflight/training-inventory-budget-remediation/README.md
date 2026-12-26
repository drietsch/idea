# R3 prospective finite cardinality correction (training only)

Exact R2 actual result: 1604 distinct premise annotation pairs from 978 rows,
322 qualified groups; inventory_unsealed, rule_inventory_budget, 0
confirmed rules, incomplete replay. Prior result and original source frozen.
No access to the private pairs or learning details in implementation. No
candidate inference or independent validation. No new corpus fetch.

Original frozen frame_grammar.py caps distinct frames at 256, alternatives
per frame at 64; original learner creates at most one frame and one template
per source receipt, with rejected alignments producing neither. On the 257th
distinct frame the entire inventory correctly remains unsealed. The 1604
qualified receipts impose an independent complete upper bound of **1604
distinct frames and 1604 distinct AST alternatives per frame**. Increase only
those two storage cardinalities to exact frozen whole population size, not a
selected subset. Allocation remains sparse, at most 1604 distinct frame/AST
pairs in total; no 1604² product instantiated. This finite correction does
not change any derivation, predicate alignment, AST, rule eligibility,
conflict or refusal policy, selection, proof, grouping or heldout split.
No weights, no ranker, no successful-row cherry-picking. Original maximum
8192 receipts, 32 tokens, 8 symbols, 256 literal alignment occurrences,
4096 matcher states/frame call and 2,000,000 rule/pair replay checks are
unchanged. Since eligible rule needs ≥2 distinct receipt groups, at most
floor(1604/2)=802 eligible rules; at most 1,286,408 rule/pair checks fits
existing aggregate bound. Any other cap still aborts, never partial authority.

Exact original learner and all earlier freeze and custody owners remain
unchanged. Wrapper validates R2 failure summary/seals and frozen source,
sets only module globals MAX_RULES and MAX_ALTERNATIVE_AST when running
original learner, then invokes exact original sealed input and original R2
checker. New R3 seal pins output summary/inventory and new capacity freeze;
original learner summary continues to cite exact R2 custody freeze. No
semantic changes, no new teacher, no validation labels. If confirmed rules
emerge, they are training-evidence-supported literal frames only; no human
accuracy or broad comprehension claim. Private data/derivations stay private.

Invocation: python3 run.py freeze R2 OUT/FREEZE-R3.json
After root checks and authorizes freeze: python3 run.py run OUT/FREEZE-R3.json R2 OUT/learning
R2 is graph-tools/a10b-root/folio-train-private-r2; OUT is new private campaign folder.
Only complete inventory or explicit sealed failure; no partial success.
