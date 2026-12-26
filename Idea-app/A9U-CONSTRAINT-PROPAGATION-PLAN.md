# A9u — exact complete-star constraint propagation

**Prospective distinct Rust application candidate; source-only plan.** No new corpus, actual A9t output, benchmark label, or current application probe was consulted in preparing this plan. No runtime source, public snapshot, existing A9r/A9s/A9t comparator, or fixed resource ceiling changes. This is a proposed algorithm and verification protocol, not a measured runtime improvement or English-understanding result.

## Objective

Reduce repeated fruitless fragment joins by proving local impossibility before a full tree is assembled. Preserve the exact finite candidate set and every supporting or weak witness, not merely the best candidate. Component alignment remains separate from dependency support and dependency syntax remains separate from executable meaning. The current context/occurrence contracts are still the constraints; do not generalize a missing context, add optional children, infer an unobserved dependency edge, or let a score decide a surviving interpretation.

## U1. Immutable structural domains

For every already-verified complete physical/component path, construct a finite constraint problem from the exact complete placement inventory. Each basic position has a joint finite domain of typed **class and parent values**, not independent guessed categories:

    ClassParent {
        class_id,
        parent: Root | Edge { head_position, relation }
    }

A value exists only where a placement explicitly consumes the complete directed edge (or explicitly witnesses root) with the matching class. No open port creates a value. Include weak or nonreusable placements exactly as in the diagnostic catalogue. Keep original member/witness references and separate reusable, lexical_admitted, protected flags. A support counter may order inspection, but cannot create or remove a value on evidence quality alone. Use deterministic order by exact typed ID and position.

A placement is a conjunction of witnessed local commitments:

- injective basic positions and exact component contexts, shapes, lexical constraints and relative basic-component order/adjacency;
- explicit consumed parents or root where the source fragment witnesses them;
- complete incoming/outgoing source star contract, including exact open-port multiset and contextual endpoint shape, relation, direction and adjacency.

Index only mathematically exact typed keys from the authenticated catalogue. A shape/context/lexical index is an acceleration, not a shortlist: include all matching literal and typed-slot entries including weak ones. Validate index completeness against every catalogue record before use, pin the catalogue and source generation, authenticate current bytes under the existing Store policy, and invalidate on mismatch. The same combined catalogue limit still counts **all** entries, not only the number returned by an index query. Count each inspected posting, rejected mapping and placed instance. No top-k, omission of hashes that are expensive to verify, or arbitrary post-source subset.

Unmatched or weak wrapper alternatives, virtual whole-parent normalization, and repeated identical wrapper variants with unresolved occurrence contracts remain explicit competing paths and block unique admission under existing rules. A completed proof cannot make an unresolved path disappear. Do not invent a new raw span or component interpretation. A new complete-coverage source acquisition requires its own separate version.

## U2. Conservative propagation to a fixed point

Let D[i] be the current set of ClassParent values at position i. Let P be the current set of placements not yet proven impossible **in this branch**. Every removal must be a consequence of the exact source contract and current domains, independently replayable; it must not rely on absence in a partial source observation.

1. **Explicit evidence join.** A placement is impossible if any vertex has no compatible class in D, any consumed parent/root commitment is absent, any shared slot equality fails, or a complete order/context requirement fails. Open ports never enter the evidence index.
2. **Open incoming feasibility.** For a placement's open incoming contract, search D[center] for a parent value with the required relation, external head position, direction and adjacency. Require at least one class in the head domain with exactly the endpoint shape/context. Reject only if every possible supporting pair is absent. Separate compatibility checks can be an overapproximation: if passing pairs cannot coexist globally, later search resolves that. An overapproximation's failure is a sound impossibility proof; success is not a proof of feasibility or an admitting edge.
3. **Complete open outbound multiset feasibility.** Remove each consumed source edge from the star inventory and require that every external attached child is accounted for by exactly one remaining port. For each placement center construct a finite bipartite graph:
   - one left occurrence per open outgoing port, including duplicate identical ports (multiplicity must not collapse);
   - one right occurrence per eligible external basic position, distinct from all mapped vertices; connect a port to a child only if some D[child] value has the exact center position, relation, direction, adjacency and endpoint class shape/context;
   - a child is *mandatory* for this placement if every remaining domain value attaches it to this center. If that position is mapped but not an explicitly consumed child, or if no port accepts it, the placement is impossible.

   Check existence of a matching covering **all** left port occurrences and **all** mandatory right child occurrences, with injective use of child positions. An optional child's attachment is not assumed; it may choose a different parent in a genuine tree. An exact finite feasibility algorithm (e.g. lower-bound bipartite flow or deterministic matching with mandatory coverage) returns only pass/fail plus replay data. For a closed star, any mandatory unconsumed attachment is an immediate contradiction. For an open star, matching failure certifies no completion can cover the multiset. Matching success is only a conservative necessary condition, since allowed edges at different centers may depend on incompatible shared class or parent values. No matching edge is licensed as an explicit dependency witness.
4. **Witness support consistency.** Remove a ClassParent value only if *all* currently surviving placements that explicitly witness that exact value at that position are incompatible. Perform this with **all** diagnostic placements, including nonreusable fragments and weak classes. Any candidate that requires a witness from an impossible placement has no complete compatible cover. Derive a separate admission-capability annotation from reusable placements and admitted classes; failure of this annotation must not remove a diagnostic value or candidate.
5. **Root and cycle constraints.** Require exactly one root in a complete tree. If every possible root value is absent, reject the branch. If root is forced at one position, remove root values elsewhere with that explicit root-cardinality proof. A cycle among committed directed parents rejects the branch even if all source stars otherwise match. Do not use ambiguous parent arcs to infer a cycle.
6. Repeat in a deterministic affected-domain/placement queue until no change. Record the exact prior branch state, rule, removed placement/value and bounded replay witness. In any complete tree extending the prior state, both its selected classes/parents and all placements compatible with that tree survive each sound removal. This is the invariant, proved by the explicit commitment, necessary endpoint matching, exhaustive witness absence and tree-structure arguments above. If a checked domain empties, reject that branch and retain the precise contradiction diagnostic. An unprocessed queue due to budget exhaustion is a resource refusal, not an empty-domain proof.

Use exact bitsets and reverse posting lists for finite IDs. Cache matching decisions only under the exact placement and domain-subset state, not frequency or similarity, and never reuse a branch-specific removal globally. Reuse an identical state only if class-parent domains, surviving placement inventory and all path/context identities match exactly; otherwise keep both states distinct. Maintain deterministic traversal and exact replay across cold/warm Store starts.

## U3. Enumerate and certify the whole candidate set

After propagation, if every domain is singleton, validate the entire parent assignment: one root, one parent per non-root, acyclic, connected and exact classes. Recompute **all** compatible placements against the original exact placed inventory and complete source stars. Compare actual omitted-child multiset with the declared port multiset after subtracting consumed edges. Verify explicit root/edge coverage and vertex coverage for the full diagnostic proof set; separately verify reusable/admitted coverage for positive candidate admission. Retain all compatible placement references (weak included); do not return only the selected branch's witnesses.

Otherwise branch on the smallest joint domain with >1 value; ties by fixed basic position, and enumerate **every** domain value in deterministic typed order. Cardinality is a computational branching heuristic, not a truth score. Explore every complete physical/component path under the same frozen policy. No branch cutoff except certified impossibility, exact identical-state replay, or the pre-existing complete-search resource refusal. The result remains syntax_candidate_requires_independent_verification at most. Preserve all prior unresolved-path, missing-cover, weak/admission and ambiguity gates: one proof is never equivalent to exhaustive uniqueness. Syntax result never asserts human semantics, world truth or learned code.

The independent checker must derive its own component paths and explicit parent domains directly from the exact authenticated source catalogues and lexical receipt. Do not call the producer's pruning or join algorithm. Prefer independent bounded parent assignment + full star matching, as the existing independent verifier does. If that verifier needs a separate exact constraint algorithm for a new candidate, prefreeze and implement it independently (different domain/flow encoding or complete-tree search), verify pruning soundness and candidate/proof set equality on exhaustive small domains, and require the complete finite candidate set, not just individual proof validity. Any checker budget exhaustion prevents admission even if the producer finishes. A producer pruning certificate alone cannot replace independent exhaustive verification.

### Minimal proof/schema boundary

    ConstraintProblemReceipt {
        exact source/lattice/component path/catalogue/generation pins,
        explicit parent-domain and original-placement inventory hashes,
        fixed limits, algorithm/version,
        complete_source_inventory_verified
    }
    PropagationProof {
        path_id, before_state_id, removed_typed_item,
        reason: ExplicitCommitmentAbsent | IncomingPairAbsent |
                OutboundMatchingImpossible { contract, mandatory_children,
                                             exact_matching_replay_witness } |
                NoSurvivingExplicitWitness | UniqueRootConstraint |
                CommittedCycle,
        relevant_source/placement/domain references,
        after_state_id
    }
    CompleteSearchReceipt {
        problem_receipt, retained paths and unresolved alternatives,
        exact contradiction/proof diagnostics, all compatible candidates
        and each diagnostic/admitting proof set, work counters,
        complete_search, resource_refusal, independent_verification
    }

Proof references cannot be truncated to manufacture a complete receipt. A compact certificate may use exact immutable ID references instead of duplicating source rows, with all hashes replayed against authenticated current data. If a proof or a complete search cannot be represented within the existing receipt or proof-reference limits, return explicit refusal.

## U4. Integration and fixed budgets

Use a distinct module/route, e.g. a9u_constraint_propose(raw) and a9u_constraint_verify(raw, receipt) on the canonical read-only Rust Store. Internal APIs accept only authenticated runtime catalogue handles and exact source-replayed component paths, never a caller's fabricated class assignment or syntax/semantic label. Optional authored-unit-test fixtures must remain private test-only entry points. CLI and local protocol first; browser only reviewed read-only routes. Compare against exact unchanged A9t on the same permitted populations; don't alter the old comparator.

**No widening any bound:** retain upstream raw UTF-8 bytes 1,024, spans 256 and original lexical inventory limits; 16 basic components per path, 8 exact classes per component, wrapper arity 4 and alignment count 16, 50,000 combined catalogue entries, 1,000,000 catalogue examinations, 4,096 placed instances, 65,536 search states/trials, 128 complete paths/trees, 4,096 proof references, 3 MiB application receipt and existing bounded independent checker work (8,000,000 structural units). Charge propagation, queue rescans, endpoint candidate scans, each matching adjacency/augmenting step, failed trials, state memo checks and proof/witness references within those budgets; no unmetered matching engine or uncounted work hidden in an index. Predeclare precise counter units and ceiling enforcement before any prospective actual case. Keep strict wall-clock/RSS policy and at most one live application child per test lane. A cap failure has no partially admitted subtree, result, score, or proof-set completeness claim.

If the stronger accounting or exhaustive certificates increase refusals, report it. Do not raise a cap or omit uncertainty to manufacture a speed or coverage gain.

## U5. Verification gates

1. **Independent authored small-domain oracle:** freeze invented typed paths, complete fragments and expected results before producer execution. Brute-force class/parent assignments for tractable sizes; test one exact complete cover, multiple competing covers, weak-only cover, weak-vs-reusable alternatives, no explicit edge despite a plausible port, closed-star extra child, duplicate port multiplicity, endpoint class/context mismatch, mandatory child infeasibility (including Hall deficiency), optional child choice, disconnected/cyclic tree, root conflict, correlated endpoint choices where matching passes but full tree fails, repeated wrapper occurrence uncertainty and missing alignment. Tamper one removal reason/domain, member, multiplicity, candidate, proof reference or source-generation pin; reject. Include exact cap/partial-output refusal and deterministic cold replay controls.
2. On finite synthetic cases that both exact old and new exhaustive algorithms complete, require **100% equality of the complete diagnostic candidate set, every full compatible placement set and admitting proof set**, plus 100% refusal of malformed/incomplete controls. Receipts may differ in implementation diagnostics and counters; compare mathematically canonical trees/proof inventories, not byte-identical method labels. Evaluate pruning only when each removed value/placement is proved impossible by the independent oracle; any false pruning is a blocker. Independent checker must verify the whole set, not only the admitted trees.
3. After the new producer/checker, bounds, source/index pins, resource instrumentation and cumulative exposure ledger are frozen, run the predeclared permitted operational tests and same-host paired timing/counter comparison. Existing exposed authored raw questions are development diagnostics only: never choose rules, cap, source fragment family or branch priority by fitting those outputs; no tuning after seeing them. Record all members, incomplete/refused paths, exact successful proof sets, cold/warm separation, bytes validated/hashed separately from parse and verification times, propagated contradictions, examined entries, placements and work units. No speed claim if integrity gates fail. No partial population scoring, replacement or exclusion of resource refusals.
4. A genuinely independent human-language gate still requires separately permitted rights+source provenance, cumulative exposure novelty screening, complete preregistered denominator, frozen candidate/checker/scorer and independent gold custody before source access. Evaluate complete raw-input trees, exact syntax component boundaries, conditional precision, all-case coverage, 100% proof/candidate-set validity and unsafe-refusal controls. If no eligible independent population exists, explicitly report unavailable; do not substitute the authored gate or infer unrestricted English competence from exact syntax.

The next decision follows the verified results. When local source support is absent, stronger propagation should diagnose the gap, not fill it. Acquire new source-backed complete-star contexts or explicit occurrence relationships under a new source version rather than inventing optional ports. Only independently grounded executable semantics can justify meaning, scope or world assertions.
