# Licensed human-language evidence research: structured tables are the strongest next path

**Metadata-only review. No corpus, annotation, SQL query record, table or
model asset was fetched. No evaluation, recruitment, payment or outreach.**
The owner chose to continue researching licensed datasets rather than recruit.
This identifies a credible *conditional* next source and a separate bounded
evaluation plan, not an already qualified heldout or a human competence result.

## Recommendation: SQuALL / WikiTableQuestions

[SQuALL authors' paper (2020)](https://aclanthology.org/2020.findings-emnlp.167/)
reports 11,276 original English WikiTableQuestions questions additionally
annotated by people with corresponding SQL expressions and lexical-to-SQL
alignments. Its [author-maintained repository, pinned commit](https://github.com/tzshi/squall/tree/ee6dda91eacafd5ee800eb3fdc5d3a6575dc47e7)
explicitly separates the [dataset CC BY-SA 4.0 grant](https://github.com/tzshi/squall/blob/ee6dda91eacafd5ee800eb3fdc5d3a6575dc47e7/LICENSE-data)
from the [MIT code license](https://github.com/tzshi/squall/blob/ee6dda91eacafd5ee800eb3fdc5d3a6575dc47e7/LICENSE-code).
The repository README identifies release 0.1.0, processed table assets,
question/table identities, manual alignment, tokenized SQL, and target
denotation. It also documents that the SQL representation needs a deterministic
conversion before the processed database executes it. That is a feature to
audit, not a reason to run the authors' pretrained models.

The source question/table family is original
[WikiTableQuestions v1.0.2, pinned tag commit](https://github.com/ppasupat/WikiTableQuestions/tree/84dd647e7a2b47661e990c490d63b49d0b84c42a)
with an independently retrieved
[CC BY-SA 4.0 license file](https://github.com/ppasupat/WikiTableQuestions/blob/84dd647e7a2b47661e990c490d63b49d0b84c42a/LICENSE).
This is a better oracle than conventional question/answer matching: there is
an independently human-specified **executable meaning** as well as a target
answer and finite input table. It directly supports IDEA's weight-free
procedural model: ground entities/columns in a table, construct a typed
operation, execute it, explain it, preserve competing interpretations.

The exact SQuALL annotation object is pinned without downloading it:

- Commit `ee6dda91eacafd5ee800eb3fdc5d3a6575dc47e7`;
  `data/squall.json` Git blob `e85b5b9af233c8087cbae3d2d76ccc9e8ce9ce81`,
  48,997,016 bytes, metadata only.
- Processed databases tree `ab77fabdd7ab02ebcaef28695a2c73d11907e9d8`;
  table JSON tree `f4366ddf58ef845f13ba49d66f4b7ad2cd0a2b23`;
  tagged table tree `34facdd0e9f61533a1af4c8c9f3821290ff4f646`.
  Five dev-ID splits are also pinned in the metadata file.
- Data license legal-text SHA-256
  `7abe19ec9bb73b36141b999b861d24ad855e808bafe0f81e84cce28556f6c297`,
  identical to the retrieved WTQ data license.
- WTQ exact source v1.0.2 commit `84dd647e7a2b47661e990c490d63b49d0b84c42a`;
  `data/training.tsv` blob `71506f6161efcbd45ab959d5f8204abb42b4e36d`,
  `data/pristine-unseen-tables.tsv` blob
  `1b90daf7f29d6b5b78ea5075e50cda364212a797`. Original table CSV, page
  metadata/HTML and tagged subtrees are pinned separately. Avoid the compact
  release archive: official metadata reports no SHA digest and does not
  declare immutable release; it omits original HTML pages noted in release
  docs. Use immutable commit and selected blobs.
- Do not assert the observed annotation count: the primary SQuALL paper
  reports 11,276, but a WTQ website metadata snippet describes a different
  17,553 total. Resolve the actual file population in a future controlled
  authorized scanner. Also do not treat `wtq-test.json` as gold-SQL annotated
  merely because it is packaged; authors describe it as a prediction target.
  The annotated SQuALL population itself is the prospective split source.

All metadata is in `OFFICIAL-ARTIFACT-METADATA.json`. Git object identity binds
content, but a future qualified fetch must independently recompute object SHA-1
with Git blob framing and raw SHA-256, then pin exact bytes, all associated
source-group identifiers, transformation metadata and interpretation version.
A metadata receipt is not a downloaded corpus or executed annotation receipt.

### Legal/source qualification still required

CC BY-SA 4.0 has no noncommercial restriction. It is not a waiver of
attribution, ShareAlike, third-party rights, or downstream licensing obligations.
Keep data, derived content and source-specific provenance separate from
MIT/Apache/etc. app code. Do not mix copyrighted question/table content or
adapted artifacts into the publicly shipped graph dump or relicense them
under the software license. No dataset redistribution is required to make
a private independent evaluation. Explicitly document authors, source version,
changes and applicable data license for any approved distribution.

Underlying Wikipedia source text requires its own compatible license and
attribution; [Wikimedia Terms of Use](https://foundation.wikimedia.org/wiki/ToU)
describe attribution by page/history link, compatible license requirements,
identifying changes and exceptions for non-text/third-party material. Verify
the historical source license and attribution at the archived source, not a
modern page assumed to be byte-identical to an old table. WTQ original page
metadata is described as giving source URL/title/table index, but availability
of an exact revision ID and all third-party notices has **not** been checked.
Attribution/page identity/exception failures exclude the entire linked source
group. No images, charts, non-textual media, external linked pages or unsupported
licenses; do not infer safety from the database MIT code license. For a bounded
textual table scope, independently establish that the released extraction
represents the entire in-scope table, handles merged cells and excludes hidden
or linked material transparently, and pin the transformation. If source
attribution/exception provenance remains unavailable for a group, withhold
it; do not promise a complete legally qualified heldout today.

Practical next action: approve a narrowly scoped rights/novelty custodian
preflight for **SQuALL plus matching WTQ textual table groups**, with no
training/test exposure to candidate agents before eligibility. No raw file
fetch or novelty scan has been performed here; the separate sealed scanner
is a future step, conditioned on source rights and authorized handling.
The broad Wikipedia family was used across earlier IDEA sources, so both a
whole-page/table-group and cross-source semantic exposure scan are essential.
This is not automatically a novel benchmark just because its name is new.

## Alternatives reviewed

| Source | Primary metadata / licensing | Evaluation fit / remaining blocker |
|---|---|---|
| WikiTableQuestions alone | [Author repository](https://github.com/ppasupat/WikiTableQuestions/tree/84dd647e7a2b47661e990c490d63b49d0b84c42a), CC BY-SA 4.0; exact v1.0.2 pins above | Human table questions and answers, but the original gold logical-form annotation covers only the first 300 training items per README. Matching answer is not independent meaning proof; SQuALL preferred. |
| SQuAD 2.0 | [Official data page](https://rajpurkar.github.io/SQuAD-explorer/) expressly releases data under CC BY-SA 4.0, independent of MIT website code. Exact [repo commit](https://github.com/rajpurkar/SQuAD-explorer/tree/eee5fdbf62f8613a7812b03419e6b29617b74fd1), dev file blob `c6fa1a89a12c90b7fbfa8f6fb437cfff27af41ca`, 4,370,528 B | Real crowd questions with extractive evidence spans or marked unanswerability. Good future separate passage-reading precision/abstention diagnostic after article-group rights/novelty. Span is not a proof of causal/event truth or exact executable meaning; answerability labels not unbounded absence. Hidden test unavailable. |
| DROP | [Original Ai2 documentation](https://github.com/allenai/allennlp-website/blob/8c27645d3942a8017891928a9caa1ddb9e4b7a4a/drop.html) describes distributed data CC BY-SA 4.0. [AWS registry](https://registry.opendata.aws/allenai-drop/) metadata says CC BY; reconcile against original release and Wikipedia grant. Original archive URL known but byte checksum not established. | Numeracy and discrete paragraph reasoning, crowd annotations. No independently specified executable gold operation/operand proof verified from metadata; need blinded semantic annotation/exhaustive finite reference. Strong arithmetic diagnostic after source and version gates, not first choice. |
| ROPES | [Original paper](https://aclanthology.org/D19-5808/) says background passages are selected from textbooks and Wikipedia, with independently authored situations/questions/answers. [Publisher card](https://huggingface.co/datasets/allenai/ropes) declares CC BY 4.0; historical info commit pins archive checksums (metadata only). | Causal/qualitative reasoning over premises and imagined situations, not externally instrumented causal truth. Textbook rights per background are not established by blanket card; hold. Exact gold executable formal program not established. |
| NLmaps v1/v2 | [Authors' Heidelberg page](https://semproc.cl.uni-heidelberg.de/statnlpgroup/nlmaps/) explicitly states NC-SA language-corpus grant for both versions; OSM underlying DB ODbL and backend AGPL-v3 are separate. | Executable geographical query meaning plausible, but noncommercial language grant does not satisfy this public application route; original historical OSM snapshot and completeness unverified. Do not fetch. |

No one of these datasets establishes independently measured A10b live
clarification necessity or whether a genuine person can resolve a model's
actual clarification in one reply. A historical SQL alignment is evidence of
intended program, not a counterfactual human reply. A snapshot table is
conditional *record semantics*, not world truth. Continue to separate
the A10b human-clarification goal from the proposed structured-table
semantics milestone. No recruitment is proposed here.
