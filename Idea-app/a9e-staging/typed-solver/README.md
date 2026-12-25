# A9e typed EPR solver — implementation slice

Source `Rust-Research/src/idea/a9_logic_solver.rs` adapts the existing Phase31
equality-free relational logic, EPR finite grounding and DPLL design into a
strict, versioned typed result/certificate producer. It does not expose
Phase31's heuristic English parser or use any external dataset, learned
weights, search over answers, lexical subsumption, graph axioms or historic
gold formulas. The independent verifier is implemented separately in
`a9_logic_verify.rs` (different module, independent AST parse/normalization,
CNF reconstruction, proof replay and direct original-formula model evaluator).
Source scope is typed hypothetical assumptions, never proof of language
understanding or actual world facts.

## Public and internal API

```rust
pub(super) fn solve_typed(request: &Value) -> Result<Value, String>;
pub fn Store::a9e_logic_check_typed(&self, request: Value) -> Res<Value>;
pub fn Store::a9e_logic_verify(&self, request: Value, receipt: Value) -> Res<Value>;
```

Pure producer output is not independently verified until the Store wrapper
calls the verifier and attaches its recomputed metadata. Public wrapper
sets `world_commitment:false`, `asserted_world_fact:false`. The verification
API discards previously attached verification metadata, checks the explicit
noncommitment flags and recomputes the receipt. No new Store records, input
text persistence or graph lookup. Public CLI/protocol names are
`a9e-logic-check-typed` and `a9e-logic-verify` (root integration). CLI
arguments are paths to request/receipt JSON files. Protocol fields are
`request` and `receipt` JSON objects.

Typed request:
```text
{
 schema:"idea-a9e-typed-v1",
 signature:{predicates:{P:1,Q:1,Rel:2},constants:["a","z"]},
 premises:[Formula...],
 conclusion:Formula
}
```

Formula tags:
- `{op:"atom",predicate:"P",args:[Term...]}`.
- `{op:"not",body:F}`.
- `{op:"and"|"or",items:[F...]}`; empty And is true, empty Or false.
- `{op:"implies"|"iff"|"xor",left:F,right:F}`.
- `{op:"all"|"exists",binder:u32,body:F}`.
- Terms `{kind:"var",binder:u32}`, `{kind:"const",symbol:"a"}`.

Unknown fields/tags, unknown or invalid symbols, missing/duplicate binder IDs,
unbound variables, duplicate constants, arity mismatches and functions or
equality are invalid. Binder IDs need only be unique within each original
formula; no variable shadowing. Signature predicate and constant namespaces
are separate, symbols case-sensitive ASCII identifiers
`[A-Za-z_][A-Za-z0-9_]{0,63}`. Constant order in request is permitted but
sorted for grounding. Request digest is SHA256 of canonical serde_json Value
serialization, not alpha-equivalence; different source encodings of the
same formula may have different request digests. Formula validation is
structural, not an English parser.

## Exact EPR search

The producer expands polarity while traversing the original AST in order.
Implies+: Or(Not L,R); implies−: And(L,Not R). Iff+:
And(Or(Not L,R),Or(Not R,L)); iff−: Or(And(L,Not R),And(Not L,R)); Xor
reverses Iff polarity. Quantifiers dual under negation. An effective
existential under any effective universal is unsupported in this initial
slice. For independent existential occurrences, fresh anonymous witness
indices after sorted declared constants; an original quantifier duplicated
by connective expansion receives separate occurrence witnesses. Domain
size max(number of constants+witnesses,1). Equality-free relational
small-model grounding may choose distinct representatives without asserting
a unique-name rule. No function terms or real-world identity.

For an EPR branch, enumerate the **full signature** atom table
(lexicographic predicate, tuple numeric order; 1-based signed IDs).
Ground universal instances in ascending domain index. CNF direct distribution:
And concatenates, Or distributes, empty And [], empty Or [[]]; remove
tautological clauses, sort/deduplicate signed literals and clauses.
Conservative resource bounds with no incomplete UNSAT claim.

DPLL scans deterministic canonical clauses, detects conflict, chooses first
unit, otherwise picks first free atom in shortest unresolved clause,
branches false then true. A SAT path yields total finite model by setting
remaining propositional atom assignments false inside this hypothetical
model. Original constants and true tuples are explicit. An UNSAT path
yields postorder flat proof with only conflict, unit and split nodes.
All proof branches must close; no solver-status shortcut, partial proof,
counterexample to missing reading or answer from bounded failure.

## Receipt / branch semantics

Pure producer result:
```text
{schema:"idea-a9e-typed-result-v1",request_sha256,
 formal_status,branches:[{branch:"premises",status,certificate},
                         {branch:"positive",status,certificate},
                         {branch:"negative",status,certificate}]}
```

Branches are P, P ∧ H, P ∧ ¬H respectively, in exact order. Branch status
`sat` or `unsat` requires certificate; `unsupported_non_epr` and
`resource_limit` have null certificates and do not claim a mathematical
answer.

SAT certificate:
```text
{kind:"model",domain_size:N,constants:{a:idx},relations:{P:[[idx,...]],...}}
```
All listed predicate relations are total in the hypothetical finite model
(omitted tuple false in the model only). Independent evaluator checks
original formulas and branch polarity directly, not the SAT search.

UNSAT certificate:
```text
{kind:"epr_refutation",domain_size:N,witness_count:W,
 atom_map:[{predicate,args:[idx,...]},...],clauses:[[signed i32,...],...],
 proof:{nodes:[
   {op:"conflict",clause:zero_based_idx} |
   {op:"unit",clause:idx,literal:signed_id,next:node_idx} |
   {op:"split",var:positive_id,when_false:node_idx,when_true:node_idx}
 ],root:node_idx}}
```
Postorder references only, final node root, every node reachable exactly
once, unit propagation under actual parent assignment, split both values of
unassigned atom, conflict actual fully false canonical clause.
The verifier independently reconstructs grounded clauses and symbol map and
then checks proof tree; an arbitrary submitted CNF is not trusted.

Formal status: checked premises UNSAT => inconsistent_premises; P or P∧H
SAT and P∧¬H UNSAT => entailed; P or P∧¬H SAT and P∧H UNSAT => refuted;
both P∧H and P∧¬H SAT => underdetermined; otherwise any non-EPR branch
unsupported_fragment, else unknown_resource_limit. Reject contradictory
certificate status combinations. Inconsistent premises do not invoke
explosion to return an arbitrary answer. Unsupported/limit is not
logical underdetermination.

## Fixed limits

Request canonical JSON ≤128 KiB, 16 premises, ≤16 predicates, each arity
1..2, ≤16 declared constants, ≤512 original formula nodes total and depth 32,
≤4096 normalization work steps, ≤16 domain size including witness constants,
≤45k grounding work steps (includes CNF merge and Cartesian distribution
pairs), ≤4096 canonical clauses of ≤256 literals each, ≤3M DPLL clause scans,
≤25k proof nodes and depth 512, ≤4 MiB each certificate. Conservative
worst-case original formula model evaluation work ≤1M visits before
emitting a model; no reliance on verifier short-circuiting. A branch that
exceeds any bound abstains, not declared false. Independent verifier has
separate replay bounds and reports nonanswer states as unverified as
appropriate. No non-EPR search output (even satisfiable finite models)
in this first implementation.

## Tests and provenance

`authored-typed-cases.json` contains 23 authored formal development cases
with expected statuses and malformed request diagnostics. Unit cases mirror
these. They are **not independent human-language evaluation**. All structured
authored requests/formulas and IDs are included in private normalized exposure
delta (94 text hashes / 40 ID hashes initial, 16 text hashes / 6 IDs
post-prefreeze additions; no raw English sentence novel to this slice). The separate verifier agent has additional authored tests/exposure
and independent checker source. Parent owns independent prospective gate
freeze and evaluator.

Focused test:
```sh
cargo test --lib a9_logic_solver::tests:: --offline --locked -- --nocapture
```

Deductive soundness is checked only relative to the explicit typed
hypothetical request. Raw source interpretation is a separate compiler and
semantic validation problem. This is a conservative EPR subset, not
unrestricted FOL or proof assistant; no claim that the Rust checker itself
has been formally proved sound.

## Actual implementation smoke results

Final exact source focused producer/independent verifier native tests passed
6/6 (53.41s compile, under 0.01s test runtime). Final executable build passed. The entire 23-request authored fixture was
run through actual `idea DB serve` check/verify endpoints against a newly
initialized empty disposable Grafeo Store (no registered lexical or syntax
graph): 17 valid results and 6 invalid requests exactly matched expected
statuses. Five entailed, four refuted, three dual-model underdetermined,
two inconsistent premise sets, two resource-limited results, one unsupported
fragment. Total checked branch receipts: 32 SAT models and 15 UNSAT proof
trees; three explicitly resource-limited and one independently classified
non-EPR null branches. Every valid result was independently reverified
through the public verification endpoint; 40 protocol calls total.
The physical DB SHA256 remained byte-identical:
`93ae7356067afa354f5d41afc6a8a04c8a3e87cd0f232108732e17c7acad0921`.
Positional CLI check and verify on the authored chain also passed.
All output JSON is private test evidence. No independent formal benchmark
or human-language corpus was accessed by this implementation slice.
