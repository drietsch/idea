# A9 evidence reader (conservative initial vertical slice)

This is a runtime Rust-only passage QA path, independent of the existing
ranking/overlap baseline, using the existing acquired A7b English graph decoder,
Phase33 learned question chart, A9c question compiler, typed conjunctive
deduction, and independent positive-proof receipt verifier. No new corpus,
neural weights, or new learned semantic frame is added.

## API

`Store::a9_read_evidence(&self, passage:&str, question:&str) -> Res<Value>`.
CLI: `idea DB a9-read-evidence PASSAGE QUESTION`. Protocol: operation
`a9-read-evidence`, keys `passage`, `question`. It only reads existing
registered priors, does not call discourse persistence or append a Store
record. The content-local ephemeral identity is the SHA256 of exact source
UTF-8 bytes; the passage is never written to a temporary file by this method.
The caller must avoid external request logging or storing outputs if handling
held-out text.

## Semantics/conservative boundaries

* Budget: 16,384 input bytes, 2,048 question bytes, 32 sentence candidates,
  512 bytes per sentence, at most eight unresolved named-reference alternatives
  and 128 emitted proof witnesses. No incomplete resource-limited proof.
* Blank lines delimit explicit passage blocks; soft linewrap stays in its
  original block. Whitespace plus uppercase following a period proposes a
  sentence boundary, not a learned general sentence detector. Unsupported
  punctuation, ambiguous periods, or any failed learned discourse parse
  rejects the whole block rather than selecting a possibly scoped fragment.
  Isolated headings, quotes, reported and negative clauses, abbreviations,
  ellipsis, complex grammar and long passages can therefore abstain.
* Each candidate is decoded by the actual registered A7b source priors.
  The existing discourse adapter produces local graph IDs and candidates.
  The existing raw question compiler obtains the actual learned event and
  wh-role graph; it does not guess the answer role from word order.
* A class constraint can be expanded against explicit positive typed local
  entity features, not inferred from dictionaries or nearest text. Actual
  deduction binds resolved local IDs and verifies positive witnesses against
  the ephemeral source snapshot. It also verifies any class constraints.
* A question name matching one or more local aliases does not establish
  identity, even if only one spelling matches. Each local candidate can be
  evaluated *hypothetically* via the actual compiler and deduction, and the
  receipt verifies the resulting conditional witness. A root verified answer
  is never emitted for these named-reference alternatives. There is no
  automatic identity confirmation or persistent reference record.
* The existing discourse snapshot uses newline-joined candidate sentences.
  The reader records an explicit mapping to original source UTF-8 bytes.
  Every output witness whole span, predicate, role mention, role ground and
  selected answer mention is checked against the joined snapshot AND original
  passage. Cross-fragment, nonlocal, stale, invalid UTF-8 and mismatched text
  receipts fail closed. Internal proof receipts retain their original
  joined-coordinate digests; only distinct original-coordinate projections
  are eligible as extractive evidence.
* A positive witness certifies typed deduction from learned candidate claims
  only. It neither certifies raw-English interpretation nor proves the
  passage externally true, complete, unambiguous or exhaustive. Source graph
  omissions do not entail falsehood; no ungrounded world fact is asserted.

## Output/scoring contract

`status=supported_by_passage_candidates` plus nonempty
`verified_answers[].answer_spans[]` yields extractive **source-supported
candidates**. Each answer has original byte offsets and witness detail.
`executions[]` contains actual typed query, joined-coordinate deduction,
proof receipt, optional class receipt, and original-coordinate answers.
`conditional_alternatives[]` (especially
`executions[].original_coordinate_answers`) must **not** be scored or shown
as a verified unconditional answer. The source of a named-reference
hypothesis is listed under `original_reference_grounds`. Every such
alternative has `identity_confirmed:false` and
`conditional_not_answer:true`. A question with multiple answers reports
all independently verified candidates, no arbitrary ranking or invented
singular answer. `unknown`, `unsupported_passage`, `unsupported_question`,
`missing_reference`, `unknown_class_membership`,
`reference_confirmation_required`, `ambiguous_reference`, resource bounds
and error are nonanswers, not false statements.

The complete authored development fixture is `authored-fixture.json`. It
is exposed development, NOT an independent benchmark. Private DB copies,
test logs, exposure hashes and CLI output are excluded. Existing verifier
and deduction implementations were only made visible to the sibling reader;
their semantics were unchanged.

## Reproduce

Use a **disposable** copy of the actual registered v7g Store and all its
companion files. From the Rust-Research crate with Rust toolchain installed:

```sh
IDEA_A9_READER_SMOKE_DB=/path/to/disposable/idea.grafeo \
  cargo test --lib a9_evidence_reader::tests:: --offline --locked -- --nocapture
cargo build --bin idea --offline --locked
```

With the same registered Store, load the authored fixture and call the
actual CLI. Do not fetch a new corpus or interpret this as an independent
quality gate. The reader does not yet support unrestricted questions,
multi-hop discourse coreference, causal/temporal/explanatory questions or
raw nested negative scope acquisition; those existing experimental semantic
engines are not silently invoked as substitutes.

Native verification on the restored registered v7g Store: all 3 focused
unit tests passed (actual runtime 13.27 s). The positive authored example
returned exactly two extracted mention spans, original bytes 2..7 (`Néva`)
and 74..78 (`Oril`), with separately verified class and positive witness
receipts. A named-reference query produced no unconditional answer, a
separate document did not inherit the previous name, and a negative block,
abbreviation fragment and multiline report wrapper failed closed. Repeating
the same input after other inputs returned exactly identical JSON; the Store
record map was unchanged. The learned `Who` role gap does not itself establish
a HUMAN type or identity. CLI compilation passed (30.06 s).
Five cold CLI invocations (8–10 seconds each) matched all expected statuses:
class candidate with two witnesses; reference confirmation required with one
conditional alternative and no answer; missing reference with no answer;
two unsupported passage cases. All 16 physical non-lock files of the disposable
Store and companions were SHA256-identical before and after the five calls.

## Integrated application verification

The full Rust test run reported 178 passing checks and no failures (one historical regression separately reproduced); the A9 actual registered-prior test was explicitly enabled on a disposable v7g copy. Five cold CLI cases reproduced supported class witnesses, conditional name alternatives, missing references, rejected abbreviation and reported-linewrap; all 16 non-lock database/companion files remained byte-identical. Real Chromium at 430px used the local HTTP workspace, displayed exact answer spans and evidence, labeled unconfirmed identity as a conditional hypothesis only, and abstained on unsupported input. No page errors or horizontal overflow. The canonical v7g graph was not mutated. These are authored development demonstrations, not independent human reading scores.
