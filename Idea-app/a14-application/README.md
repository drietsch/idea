# A14 — conditional dialogue intent

A14 is an additive, source-neutral native Rust application path for a bounded *authored* plan and date-constraint dialogue. It does not execute calendar actions, accept gold programs or semantics, retrieve external facts, or establish broad human-English understanding. The original A13b interfaces and data model are unchanged.

## Run the application

```sh
cargo test --locked --manifest-path Rust-Research/Cargo.toml --lib
cargo build --locked --manifest-path Rust-Research/Cargo.toml --bin idea
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7j-public/manifest.json ./a14-data
```

Save the following as `request.json`:

```json
{"schema":"idea-a14-dialogue-intent-request-v1","prefix":[{"actor":"user","text":"Plan a review before 2027-01-05."}],"target":"Check 2027-01-04."}
```

```sh
IDEA=Rust-Research/target/debug/idea
"$IDEA" ./a14-data/idea.grafeo dialogue-intent-propose request.json > receipt.json
"$IDEA" ./a14-data/idea.grafeo dialogue-intent-verify request.json receipt.json
python3 Idea-app/a14-application/smoke.py "$IDEA" ./a14-data
```

The command returns an executable **conditional** symbolic comparison. The target plan remains an open reference, even if only one local introduction is known. A revision such as `Instead on 2027-01-04.` retains each applicable path alternative and records the replaced constraint in append-only history; untouched constraints are independently preserved. `Also after that date.` retains the cross-product of known plan and date-reference alternatives rather than automatically picking the latest mention. Historical Checks are not executed, prior assistant text is not authority, and unknown or unresolved prefix context cannot make the final context complete. A zero-candidate recognized open reference remains open. Missing, unsupported or resource-limited interpretations abstain; no truncated candidate prefix is passed as a complete meaning.

## Bounded evidence contract

The declared scaffold is `Plan a/an TOPIC OP DATE.`, `Also OP DATE.`, `Instead OP DATE.`, `Check DATE.`. Dates are explicit Gregorian ISO dates or the open phrase `that date`; other temporal language is unsupported. Four relation lexemes are acquired from fixed authored contrast observations, retaining the exact finite comparison survivor set and independently checking their A12 evaluator receipts. The six typed date relation hypotheses are not hidden neural weights. This is scaffolded grammar plus bounded operational concept acquisition, not general grammar learning or a benchmark-specific translator.

Physical Store access is locked read-only, with an exact committed Book generation digest. The file-based CLI uses existing strict JSON duplicate-key/trailing-input checks with 32 KiB request and 2 MiB receipt transport limits, exact arguments, and no generic writable JSONL service route. Exact current replay verifies the complete receipt before accepting it; every accepted intent remains conditional and explicitly states zero graph writes, no external action, no world commitment and no verified final intent. Cooperative lock files are not graph records.

This path is a prerequisite for a licensed, prospectively qualified human dialogue-to-typed-program annotation diagnostic, not evidence that the author-defined scaffold understands unrestricted dialogue. A scorer must independently validate exact annotation structures and typed meaning/evidence; no source rows, current assistant answers, oracle flags or gold programs have been provided to the engine. A future narrow source result must distinguish program alignment from actual world execution, and cannot replace the independent broad human-English competence gate.

## Native authored results

Using exact Rust 1.101.0 with the locked dependency set and Grafeo 0.6.4, the integrated application passed **444/444 native library tests** (437 previously, seven new authored test groups). All three prior actual Store reader smoke tests also passed when explicitly executed on a restored v7j copy. The independent focused source review passed six tests. The authored mathematical tests independently compare 486 finite date-relation outcomes; the runtime acquisition checks 18 finite evidence cells and 72 label comparisons against the fixed authored contrast observations.

The actual CLI executed 12 authored dialogue cases plus 12 exact replays on a fresh Grafeo working graph. The true/false date boundary cases, two preserved revision alternatives and four plan/date-reference alternatives matched their declared outcomes; unsupported, no-authority, invalid date, zero-antecedent and budget cases withheld proofs or final claims. Incomplete historical Check context remained open even when a later literal plan was processed. An actual restored public v7j graph separately passed propose/replay. Ten CLI transport/replay adverse controls and the generic writable-service refusal passed. All 19 restored graph non-lock files and the fresh working graph's non-lock file remained byte-identical across read-only queries. See [authored native results](AUTHORED-NATIVE-RESULTS.json) and [verification](VERIFICATION.json).

No new source corpus or human coverage measurement was accessed.
