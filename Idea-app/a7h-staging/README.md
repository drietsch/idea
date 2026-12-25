# A7h: raw English structural scope and acquired operational operator binding

New module `Rust-Research/src/idea/a7h_raw_scope.rs`; root integrates it in
the actual Store/CLI/protocol/web. This is a bounded development slice, not
an independent human-language evaluation. No new corpus was fetched, no
MASC/held-out inputs or public snapshot agent files accessed. All linguistic
evidence comes from already-admitted EWT TRAIN syntax/lexical priors and
PropBank EWT TRAIN complete role frames registered in private v7f.

## Architecture and evidence

1. Read the actual registered EWT lexical lattice with original UTF-8 byte
   offsets. Preserve exact and lowercase-form readings, and expand only
   *observed* wrapper-component paths whose component bytes exactly cover the
   original span (e.g. did + n't). No spelling substitution. Source readings
   marked Typo or Abbr remain diagnostic but are not used to reinterpret raw
   input silently (this prevented a spurious source typo that→than ADP path).
   Unknown capitalized alphabetic nominal is only a local syntactic proposal.
2. Build a deterministic grammar index from actual EWT source
   `argument_shape`, `complement_or_subordinate_shape`, `nominal_shape` and
   `negative_attachment_candidate` records. Project ordered dependency
   relation+side, UPOS, VerbForm, Polarity, DET PronType, nominal argument
   UPOS projection; aggregate actual unique source document and sentence IDs,
   require >=2 source documents, retain original source ordinals. Actual
   source audit found matrix negative Inf+nominal nsubj+Fin aux+negative PART
   advmod+ccomp Fin in 16 documents, and directly attached embedded negative
   ccomp of Fin parent with SCONJ mark+nominal nsubj+Fin aux+negative PART+
   object in 7 documents.
3. Recursive syntax parsing consumes every source token (terminal final period
   is the only ignored punctuation), checks actual observed complement-parent
   links and local negative cue attachment by exact observed lexical lemma,
   surface, class, host class and dependency relation/side. Each root/child
   and cue has original span and actual source support. A nested tree
   preserves each clause boundary and cue path; no nearest-verb heuristic.
   The parser is deliberately limited to local nominal/event children and one
   verbal ccomp/xcomp per node, at depth <=3 with explicit token/path/state/
   candidate budgets. Budget overflow abstains, not silent truncation.
4. To license an operational clausal operator key, intersect the actual
   syntax tree's ordered local nominal/complement dependency slots with
   actual *complete* PropBank frame rows for the exact root lexical lemma,
   voice, relation, side and case lemmas; allow observed nominal UPOS
   generalization only within actual learned nominal shape evidence.
   Preserve exact roleset alternatives, source ordinal and document support.
   A multi-document role relation observation is required to ground an
   operator-key candidate. No ccomp→Report or xcomp→Plan universal rule.
5. The structural cue relative to an outer clause yields Matrix/Embedded
   hypotheses. Data may license multiple participant attachments while all
   operator/boundary analyses agree. In that case require exactly one
   multi-document roleset-backed operator key and identical lexical operator
   signature and scope boundary across *all* structural alternatives;
   explicitly retain unresolved participant-attachment alternatives and
   mark full argument interpretation unresolved even when all scope alternatives have a roleset-backed operator. Any distinct boundary,
   operator/sense, unresolved token path, nested operator, quantifier scope,
   multiple cues, or otherwise unsupported relation blocks execution.
   Equivalent scope candidates are grouped by their canonical structural
   signature with all source syntax tree indices and distinct evidence
   alternatives preserved, not silently selected.
6. Semantic operator family is **learned only through attested operational
   contrast measurements**. The caller must attest that the finite domain
   exactly consists of the applicable supplied A7e families (Report and
   Plan for a clause, or Every and Some hypotheses for quantifiers). This is
   not a claim that arbitrary English has only those meanings. Acquire
   against same exact operator key (lemma, roleset, complement relation,
   voice, cue lemma/class/kind), using the actual previously activated
   A7e `negation_scope_apply` program. Each observed truth eliminates
   inconsistent family candidates. Require at least two unique worlds and
   both Matrix and Embedded observations before a unique learned binding
   can be used. No pre-seeded lexical-family label, no classical weights.
7. Store immutable acquisition specification, observations, candidate
   predictions, policy and graph provenance, link to actual activated scope
   policy and lexical/syntax/role records. Raw apply replays acquisition from
   these source priors and the current active A7e policy, checks binding and
   policy digests, requires the same exact grounded operator key and unique
   boundary, then calls the actual typed scope program and returns its
   formula and conditional result. Policy challenge/contradiction blocks
   prediction; historic evidence is not erased.

## Scope of semantics

A7e's executable model currently accepts the supplied finite operational
families Report, Plan, Every and Some with Matrix or Embedded boundary.
It does not represent nested arbitrary proposition formulas or prove
actual-world facts. A7h's raw bridge therefore conditions only on an
explicit supplied closed World (actual value, complete report/plan logs,
finite population); negative content does not imply actual negative event,
and missing open-world evidence never counts as a false proposition.
A supported raw structure does not prove its embedded content, actor
identity or speaker's actual assertion. The controlled family feedback
learns the operator mapping **in the caller-attested operational domain**,
not universal lexical meaning.

- Matrix reporting negation executes the acquired formula
  `Not(Report(Positive))`; embedded reporting negation executes
  `Report(Negative)`. The distinction follows the real A7e acquired active
  program, not a hardcoded English translation in A7h.
- Plan family is independently acquired under another exact operator key;
  it is not guessed from the word plan.
- Nested say/believe paths survive as structural candidates, but A7e cannot
  encode nested formulas, so no flattened scope prediction.
- Every/Some nominal quantifier structures propose competing Matrix/Embedded
  scopes; no ambiguity selection from syntax alone. Local quantifier phrase
  diagnostics preserve actual acquired DET/nominal support even if whole
  clause parse exceeds budget. No is not automatically Some+Not, and its
  logical scope remains unresolved. Never lacks licensed negative morphology
  in this source prior, so it remains an observed lexical diagnostic and
  abstains; no invented temporal/negation meaning.
- Contracted didn't has exact observed lexical wrapper segmentation;
  acquisition key uses the source-evidenced shared lemma not and class,
  so it can reuse the same operational program without editing raw text.

## API and reproduction

Actual Store methods / CLI:
- `a7h-scope-propose SENTENCE` — acquired structural alternatives only.
- `a7h-scope-acquire BINDING POLICY SPEC_JSON` — caller-attested closed
  operational family domain and raw/world/truth observations; immutable
  acquisition receipt.
- `a7h-scope-status BINDING` — stored acquisition evidence.
- `a7h-scope-apply BINDING POLICY SENTENCE WORLD_JSON` — verified
  conditional raw scope prediction, or explicit abstention.

Use copied private v7f Store with all verified sidecars. Do not write to the
frozen evaluation candidate or public snapshot. The authored example specs
and supplied worlds in `demo/` are separate from the independent gate.

```bash
export PATH="$PWD/graph-tools/cargo/bin:$PATH"
export CARGO_HOME="$PWD/graph-tools/cargo" RUSTUP_HOME="$PWD/graph-tools/rustup"
export IDEA_A7H_SCOPE_SMOKE_DB="$PWD/Idea-app/a7h-staging/private/dev-db/idea.grafeo"
cd Rust-Research
cargo test --lib a7h_raw_scope::tests:: --offline --locked -- --nocapture
cargo build --bin idea --offline --locked
cd ..
B=Rust-Research/target/debug/idea
D="$IDEA_A7H_SCOPE_SMOKE_DB"
Q=Idea-app/a7h-staging/demo
"$B" "$D" negation-scope-simulate a7h-demo-policy
"$B" "$D" a7h-scope-propose 'She did not say that he helped a dog.'
"$B" "$D" a7h-scope-acquire a7h-demo-report a7h-demo-policy "$Q/report-acquisition.json"
"$B" "$D" a7h-scope-acquire a7h-demo-plan a7h-demo-policy "$Q/plan-acquisition.json"
"$B" "$D" a7h-scope-apply a7h-demo-report a7h-demo-policy 'He did not say that she helped a dog.' "$Q/apply-matrix-world.json"
"$B" "$D" a7h-scope-apply a7h-demo-report a7h-demo-policy 'He said that she did not help a dog.' "$Q/apply-embedded-world.json"
"$B" "$D" a7h-scope-apply a7h-demo-report a7h-demo-policy "She didn't say that he helped a dog." "$Q/apply-contracted-world.json"
"$B" "$D" a7h-scope-apply a7h-demo-plan a7h-demo-policy 'He planned not to help a dog.' "$Q/apply-plan-world.json"
"$B" "$D" a7h-scope-propose 'She said that he believed that they did not help a dog.'
"$B" "$D" a7h-scope-propose 'Every boy did not help a dog.'
"$B" "$D" a7h-scope-propose 'Some boy did not help a dog.'
"$B" "$D" a7h-scope-propose 'No boy helped a dog.'
"$B" "$D" a7h-scope-propose 'She never said that he helped a dog.'
```

Choose new binding/policy IDs when repeating against a DB with existing
immutable records. The actual tests use unique process-specific development
IDs, compare observations and held-apart synthetic complete worlds to the
existing independent A7e oracle, and challenge the policy after cold recovery.

## Measured authored development results

Final exact module SHA256 `d18b6dac9dd7c3e68ad2e024b0117cbd63b064a69a79e04881cf4e9a1c2ebd0f`. Actual registered-prior integration test passed on a disposable v7f clone (25.82 seconds on exact final source; preceding fresh-clone run 25.91 seconds):
- Matrix report sentence: 26 full syntax trees, 1 grouped structural
  operator/boundary candidate; embedded report: 26 full syntax trees, 2
  grouped alternatives (one licensed roleset + one unresolved participant
  attachment group, both agree on Embed).
- Two caller-attested observations acquired say.01→Report; two more
  acquired plan.01→Plan using the source-supported matrix xcomp
  "She did not plan to arrive." (the originally attempted "leave" sentence
  remains ambiguous) and embedded "He planned not to help a dog.".
- Four new Report raw sentence/world compositions succeeded, including both
  contracted matrix and embedded inputs; matched the independent A7e oracle.
  Cold reopen reproduced the binding and executable result; contradictory
  A7e measurement caused raw prediction to abstain without erasing evidence.
- Nested belief example: 30 full source-supported syntax trees, two grouped
  scope alternatives; no flattened execution.
- Every/Some examples: 56 full trees each, two explicit quantifier scope
  alternatives each, ungrounded and not executed. No full clause exceeds
  parser budget and abstains; actual CLI retains one acquired local nominal phrase
  No boy (bytes 0..6), operator No (0..2), Matrix/Embedded alternatives and
  complete_clause_scope_confirmed:false. Never,
  unknown operator, affirmative sentence and multiple negative cues
  abstain or remain unresolved. No test corpus touched.

Actual canonical Report CLI demo also ran successfully on a fresh copied v7f DB against the immediately preceding semantics-identical metadata variant (the final source additionally marks full argument parsing explicitly unresolved): active A7e policy, one immutable acquired Report binding receipt, embedded raw application produced `Report(Negative)`, answer true while supplied actual=true, replay verified and no world commitment. This is a real operational grammar/grounding bridge, **not an evaluation of
human-level English scope comprehension**. Main limitations: conservative
complete clause shape coverage, no arbitrary lexical substitutions,
operator sense/domain must be attested and measured, no general pragmatic
scope, no entity resolution, no nested proposition execution, and quantifier
scope semantics still needs additional grounding.

## Exposure deltas

- Prior pre-freeze authored phrases and all planned examples:
  `private/prefreeze-authored-exposure-delta.json.gz`, 82 text hashes /
  22 IDs, SHA `1ff8c564557d7cf1dc592aadf51d1e6c0dccb29996a94afe4e4e031fb7c1c585`.
- Post-prefreeze plan-arrive example and operational feedback identifiers:
  `private/post-prefreeze-authored-exposure-delta.json.gz`, 15 text hashes /
  5 IDs, SHA `55257cb848e9505d88fa0e4a7cee234ddd31371ce96324c947005c2f2ae072a4`.

Merge both into the later cumulative ledger. No new MASC or held-out corpora
accessed. All copied DBs, source graph audit and detailed probes remain
under ignored private staging. Only code and authored demo specs/docs are
source-only deliverables.
