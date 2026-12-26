# A9r R2 finite fragment composition

`Rust-Research/src/idea/a9r_compose.rs` is a pure, bounded Rust syntax composer
over the exact registered fragment catalogue and complete raw lexical lattice.
It does not read a corpus, select a semantic role, infer scope, assign a number,
execute a scene question, or commit facts. The application must separately
validate the registered catalogue and lexical receipt and run the independent
R3 verifier before displaying a unique verified syntax proposal.

## Search and proofs

1. Validate source digest, exact UTF-8 span/surface/lemma receipts, lexical
   schema and false claims. Enumerate all complete non-overlapping raw span
   paths, retaining alternative segmentation; only whitespace may be skipped.
   A complete path with unavailable readings or an absent full cover remains
   unresolved. Any reusable or weak observed wrapper analysis is not interpreted
   by this version and blocks conditional admission. No lexical alternative is
   silently discarded for being weak.
2. Instantiate **all** catalogued fragment bodies, both reusable and
   nonadmitting, against each fully lexicalized path. A placement maps
   fragment-local vertex IDs injectively to path-local token indices, matches
   exact lexical shape/feature and literal lemma hash or declared slot, and
   satisfies all recorded order and true/false adjacency constraints. Preserve
   exact reading IDs. A fragment's open boundary does not supply an edge.
3. Join placements supplying as-yet uncommitted internal parent edges or an
   explicit source root. Merge only identical overlapping reading IDs and
   identical directed parent/relation commitments. Reject multiple roots or
   partial cycles. Deterministic minimum branching chooses a search variable,
   not a preferred hypothesis; examine every possible placement for it.
4. At a complete tree, replay the full set of possible placements against its
   exact incoming edges/root and complete outbound child-stars. For each vertex,
   subtract internal child edges from the actual star; compare remaining child
   multiset with all source open ports using exact relation, endpoint shape,
   before/after direction and adjacency. Omitted endpoints must actually be
   outside the instance. Extra children, missing children, wrong relation,
   direction, adjacency and multiplicity refuse. Require every source token,
   every directed edge and the root covered by compatible explicit placements.
   Open ports alone never satisfy edge coverage.

Memoization keys contain the complete partial reading and parent assignment.
They deliberately do **not** contain open port state because the composer
never commits to a particular partial placement or accepts its port evidence
at this stage. All ports and all placement support are checked anew against
the final tree. Two paths to an identical partial assignment have identical
future explicit assignments and identical complete-tree compatibility checks.
This is not a lossy context quotient.

Candidate identity is SHA-256 of exact serialized `Tree` (selected lattice
span indices, aligned reading IDs, root, ordered child/head/relation edges),
prefixed `a9rc-`. Distinct exact reading IDs or distinct typed trees stay
distinct even when provenance variants might later be shown equivalent. A
candidate retains **all** compatible placement instances as diagnostics;
its `proof_instances` contain only reusable fragments whose chosen readings
are all admitted. Only that proof subset may give `reusable_cover`. A complete
nonadmitting alternative still blocks unique admission. `protected` is the
conservative OR over compatible fragments' protected vertices, not a resolved
negation/visibility/location/reference meaning. Scope remains unresolved.

## Exact pure API

`compose_finite(&FragmentCatalog,&A9rLattice,raw_text,&ComposeLimits)` returns
`Res<ComposeResult>`, schema `idea-a9r-compose-v1`. It records the exact source,
catalogue and lattice receipt digests; path, examined catalogue-entry,
placement and search-state counts; all canonical complete candidates; and
diagnostic paths with missing explicit parent/root evidence or no complete
compatible-star cover. It never writes to the graph.

A single complete reusable candidate with all selected lexical readings
admitted, no unresolved lexical path and no wrapper blocker has status
`syntax_candidate_requires_independent_verification`. That is not an admitted
human parse. Multiple candidates yield `abstain_ambiguous_syntax`; a sole weak
candidate yields `abstain_unadmitted_syntax`; no complete candidate yields
`abstain_no_complete_syntax`. Reusable and weak wrapper paths respectively
yield `abstain_unsupported_wrapper` and `abstain_unresolved_weak_wrapper`;
unknown lexical paths yield `abstain_unresolved_lexical_path`. A refused
upstream lattice yields `abstain_lexical_lattice`. All competing complete
candidates remain diagnostic when these blockers exist. Any deterministic cap
returns `abstain_resource_limit`, `complete_search:false` and **zero** returned
complete candidate claims, including previously found candidates. The graph
catalogue and public application must not accept caller-injected synthetic
catalogues or lattices; pure synthetic input is for native tests only.

Bounds: actual upstream 1,024 UTF-8 bytes and 256 lattice span edges; maximum
50,000 registered catalogue entries, 16 path-local tokens, eight readings
per span, 4,096 placed fragment instances, 65,536 search states/mapping/join
trials (rejected trials count), 128 distinct complete candidates, 4,096 total
emitted diagnostic and proof placement references, and a separate 1,000,000
catalogue-entry examination cap across every complete known lexical path.
Resource caps are deterministic, not evidence scores. A caller may use
strictly smaller positive test caps, but not broaden this declared domain.
These are machine-domain bounds, not human-language competence bounds.

## Authored mechanics tests

Five focused pure native tests use invented token source `XevYul zix`, with
three typed path vertices and two overlapping edge fragments. They require a
new three-token typed tree formed from the two compatible stars, explicit
root and consumed edges, deterministic proof output, and demonstrate that an
open incoming port alone is insufficient. Controls vary endpoint
direction/adjacency, duplicate omitted-child multiplicity, closed-star extra
child, nonreusable source fragment, competing complete relation tree, weak
lexical reading, an unknown merged tokenization path, weak/reusable wrappers,
candidate cap, search state cap and source/lemma receipt tampering. All
fixtures are invented and explicitly test-only; they do not represent EWT
source rows, human syntax, human intent or semantics. Additional independent
authored oracle cases are separately sealed by the evaluator. Actual source
registered catalogue/CLI verification must be reported separately, including
negative coverage results and independent verifier exhaustion.
