# A14 independent typed annotation comparator (strict subset)

This is a scorer-side, separate native Rust executable. It is not part of
the IDEA runtime, an original SMCalFlow executor, a general Lispress parser,
a translator for A14, or a semantic-understanding result. No VALID/train/test
archive, dialogue row, gold program, or corpus label was fetched or used.

## Source and independent scope

Formal representation clues were checked in the exact official public **code**
repository at commit `bbd16fe69687b1052a7b5937ee7d20b641f2e642`:
`https://github.com/microsoft/task_oriented_dialogue_as_dataflow_synthesis`.
The original code has an MIT license (official LICENSE Git blob
`3d8b93bc7987d14c848448c089e2ae15311380d7`, 1162 bytes; code-license text
SHA256 9906940f61b1f0b533fa7d99baf55178b2808fbe113ea51dfbfad8572ccd5f2b).
This implementation is independently authored Rust and does not include that
Python source. The data grant is separate, and source qualification remains
on hold. Exact official Git blob framing and source byte SHA256 verified:

| File | Bytes | Git blob SHA1 | SHA256 |
| --- | ---: | --- | --- |
| src/dataflow/core/program.py | 2483 | 584cb785170fe6364c7fcd52afa95376fc5965e5 | c7e34eb7b6c42c30e052b1f847a8cd4a5c32bb3d448cac69912f2e9681754613 |
| src/dataflow/core/lispress.py | 28069 | 0f5a56e890a82d9bcb327e4e4114f45e8cbf18cf | a00fe02f8c8518c28cc641d42dc1d2f6291c45f7603bef5eac01b1492c74deb2 |
| src/dataflow/core/sexp.py | 4776 | 59f00f62ab3e1b399bf40ef09756bfba105311f5 | ffde6493217a8977a6bc0cfd80f53612938fd3a495f439f515f88ee8e944a327 |

Metadata-plan archive SHA256
`df423fc6b19fa3d978925f255f5ab58c1d32fd1b058841ae0e590d4ee8315cbc`.
Any incidental official code examples are represented separately in a private
hash-only exposure delta (SHA256
`fec5cabf7c92910b04b3d916fdeb2022d74cdd1d34021040ce5a32cb1e3b2912`,
29,835 text/window plus 20 ID hashes; merge before F0). They were not fixtures.
No source code or code-example strings are included in this archive.

The strict supported representation is defined below; code observations inform
syntax only. There is no assumption that arbitrary original source annotations
fit this subset or that official types and library semantics are independently
known. The assessor must independently freeze an exact signature registry
prior to any source intake. **Do not derive operation declarations from gold.**

## Registry format (one S-expression, exact declared types)

```text
(registry
  (type Number 0)
  (type String 0)
  (type Wrapper 1)
  (type Token 0)
  (reader TokenText String Token)
  (signature combine () (pos Number Number) Number)
  (signature wrap (String) (pos String) (Wrapper String))
  (signature Packet () (named (size Number) (tag String)) Token))
```

All examples above and in tests are authored. Declarations do not install
or execute semantics. Type constructor arities (0..8) and every parameter
and result type are exact. A signature is keyed by operation name and ordered
explicit type arguments (closed, monomorphic specialization; no inference of
type-variable substitutions). Positional arguments preserve position; named
markers must be unique/exact and all required roles supplied, with their
**source order preserved**. Lowercase named operation declaration, unknown
operation/type/reader, duplicate declaration, unknown key, argument type/arity
mismatch and missing type specialization explicitly refuse. No type erasure,
implicit coercion, inferred argument roles, assumed commutativity, field
sorting or optional loose matching.

## Supported strict program representation

- Exact UTF-8 scalar strings with strict JSON-style quote/backslash/control
  escapes, Unicode escape and surrogate pair validation. No Unicode
  normalization. Bare Number integer limited to signed i64 canonical decimal;
  nonnegative canonical i64 Long suffix L, Boolean, String distinct. No float,
  exponent, noncanonical signed/leading-zero integer, null or implicit symbol
  value. All primitive type names must be independently declared at arity 0.
- Prefix result annotation `^TYPE expression`, optionally parameterized
  type `(Constructor TYPE ...)`; validates exact inferred type from the fixed
  registry, not a gold type guess. Exact operation type argument syntax
  `(^(TYPE ...) name args...)` requires a matching signature specialization.
  Reader `#(Schema value)` requires an explicitly declared primitive reader
  input and resulting type; the schema tag and value kind remain in the AST.
- `(let (x0 EXPR x1 EXPR ...) EXPR)` at the root only, sequential,
  one body and no shadowing/rebinding, forward/unbound references, nested
  lets, hidden external references, ascribed variables/let, or noncanonical
  binder spelling. Bound variables can be alpha-renamed only within exact
  declared scope. Every binding and reference dependency is retained even if
  unused; no inlining, CSE, reordering or duplicate collapse. Lambda, do,
  ExternalReference, unsupported bare symbols, symbol escapes, other
  reader/operator/forms and undocumented type/library behavior refuse.
- The canonical typed representation is serialized with exact type annotations
  and normalized sequential binder IDs; reparsed and replayed to exact
  canonical stability within budget. A separate structural comparison uses
  paired source binder names rather than the serializer IDs, and must agree
  exactly. It compares all calls, type arguments, argument order/role, literal
  values/kinds, reader/schema tags, binding dependencies and body structure.
  This is representation equivalence, not proof of denotational equivalence
  or a linguistically correct parse.

## Reproduce

No dependencies, Rust 1.101.0 tested.

```sh
rustc --edition=2024 --test typed_annotation_compare.rs -o comparator-tests
./comparator-tests
rustc --edition=2024 -O typed_annotation_compare.rs -o typed-annotation-compare
python3 cli_smoke.py ./typed-annotation-compare
```

At the time of this archive, 11/11 native Rust tests passed (including 144
authored independent binding-edge contrast checks), plus 11/11 native CLI
authored controls. The test binary and other generated files are not included.

Modes (freeze before any source evaluation; one mode is not fallback for
another):
```sh
./typed-annotation-compare compare REGISTRY LEFT_PROGRAM RIGHT_PROGRAM
./typed-annotation-compare source-pair REGISTRY ORIGINAL_PROGRAM FULLY_TYPED_PROGRAM
```

`compare` validates both inputs to the exact same typed AST domain; all
implicit types must be determinable by the frozen registry. `source-pair`
additionally requires each right-hand non-reference literal, reader and call
to carry its explicit correct result annotation. This is a fixed stricter
source-pair admission condition, never a post-failure relaxation. Let-body
result and variable reference type derive from scope; their ascription is
outside this subset. A source annotation outside the subset is **refused**,
not silently normalized into a hit. Freeze whether a valid source pair
qualifies a target before measuring a candidate. Do not equate annotation
matching with meaning, reference resolution, action success, or world truth.

Exact comparison completes with status exact_match or different; otherwise
no match result. Independently validate each side, including if the other
refuses: side status invalid/unsupported/input_error/resource_refusal etc.
Left/right outcomes, including the match boolean and metrics, are **row-private
assessor data**. The executable emits only fixed-schema aggregate metadata,
never source strings/canonical literal text or partial AST. A match with a gold
alternative is a separate recall diagnostic if candidate remains ambiguous,
not unique human intent. Keep the comparator/registry pinned in isolated scorer
custody, not candidate process, and do not send row-level responses to builders.

Caps per registry/program input 32,768 raw bytes, AST syntactic nodes 1,024,
depth 40, symbol 128 bytes, decoded string 4,096 bytes, top-level bindings 32,
registry declarations 128, canonical output 256 KiB (reparse still subject to
node/depth caps). File reads require observed regular non-symlink input, exact
byte cap plus one byte guard, and exact UTF-8. Local trusted scorer custody
must authenticate files independently (not a hostile concurrent filesystem
race defence). No graph, model, database, network, or external effects.

## Relationship to A14 and next gate

The current A14 application produces a symbolic date-intent branch/conditional
proof JSON with opaque topic, date operator and explicit context anchors. It
does not emit independently registry-pinned original typed Lispress. This
comparator cannot yet validly compare those A14 candidate objects to source
annotations; no native A14 structural coverage result is established. A
separately reviewed, prospective and losslessly typed mapping, without inferring meanings from gold, would be necessary. Unknown actual library
types/operations, source references/revisions and scope remain held. Actual
source-body reception, license/provenance/group novelty, raw/custody split,
frozen candidate, candidate-blind gold alignment and independent source
population remain separately gated. This source-only prerequisite does not
advance the independent human-English or autonomous Rust coding gate.
