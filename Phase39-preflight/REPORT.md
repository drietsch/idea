# Phase 39 — Mathematical operator composition learned from raw measurement
All five preregistered gates passed. No LLM, neural weights, or learned numeric sense rankings. This is a bounded coordinate-world demonstration.

## Learned programs
A separate observation simulator supplies raw triples of two coordinates and one magnitude per object, plus particular requested feedback. The engine is given the seven English labels, expected arity/result type, a typed integer-program grammar and a minimal question frame; it is **not** given the formulas.

It invented executable equivalents of:
- distance(A,B) = abs(x(A)−x(B)) + abs(y(A)−y(B)); learned the Manhattan operation rather than being given it as a primitive.
- left of(A,B) = x(A) < x(B).
- above(A,B) = y(A) < y(B).
- larger than(A,B) = magnitude(B) < magnitude(A).
- next to(A,B) = distance(A,B) = 1 (reuses the learned numeric procedure).
- upper left of(A,B) = above(A,B) AND left of(A,B).
- horizontally between(A,B,C) = (left of(A,B) AND left of(C,A)) OR (left of(A,C) AND left of(B,A)); a ternary relation composed from four binary procedure calls.

Structural complexity and exact equivalence prune candidates. Counts merely choose which observation to query next; no maximum-score interpretation decides meaning. 640 training scenes; 50 distinguishing queries, five additional counterexamples and seven all-training verifications; 4,566 oracle outcome checks. 
The new graph persists typed executable procedures, reuse edges, observations and corresponding evidence. Previous Phase 38 files were preserved byte-for-byte; the new spatial graph references that digest as provenance but does not yet share earlier primitives.

## Independent tests
- 2,048 new simulated scenes generated after preregistration, with much larger coordinate/magnitude ranges.
- 14,336/14,336 direct evaluations correct.
- 86,016/86,016 controlled English questions correct with all six possible permutations of the arguments; 6,144/6,144 malformed/unknown questions correctly abstained.
- Independent Python AST executor confirmed all 86,016 numeric/Boolean results and all 55 feedback labels. Checked metric symmetry, triangle inequality, adjacency and composed relations over 15,625 finite three-point configurations. This finite check is not a universal proof over all integer coordinates.
- One native test passed; retraining after recompilation produced byte-identical graph content, and two independent cold evaluations emitted byte-identical results. Freeze remained valid.

## Limitation and next research
The observation world, coordinate representation, typed primitive grammar and minimal sentence frames are supplied. Therefore this demonstrates executable mathematical meaning acquisition, not unrestricted English or physical perception. The next important test is transfer to real, externally acquired observations and human-written English with no supplied predicate or grammatical slots. Use independently licensed data, preserve exposure hashes and abstain when evidence does not justify a meaning.
