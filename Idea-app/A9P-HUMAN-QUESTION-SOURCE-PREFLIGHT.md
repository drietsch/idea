# A9p human-question source contrast feasibility (label-blind development)

The official [CLEVR-Humans dataset](https://cs.stanford.edu/people/jcjohns/iep/) provides human-written visual questions and answers; [CLEVR v1.0](https://cs.stanford.edu/people/jcjohns/clevr/) provides complete scene annotations for its training images. Both releases identify CC BY 4.0 as their data license. We fetched only the exact human TRAIN member and exact scene TRAIN member using a pinned byte-range transport. The public training documentation's archive member spelling was stale: the first frozen path gate refused before any member body was fetched. A separately authorized metadata-only central-directory audit established the actual unique paths; a new source-layout-only transport was frozen before fetching those two members. No whole archive, image, generated-answer/program member, validation/test member, answer value, or functional-program value was read.

The source scanner's exact development result:

| Stage | Result |
|---|---:|
| Complete source scenes validated | 70,000 |
| Indexed objects | 455,632 |
| Observed total objects per scene | 3–10 |
| Human questions joined to distinct original train image groups | 17,817 |
| Bounded whole-scene lexical layout candidates | 1,100 |
| Acquisition / reserved groups in prefilter | 888 / 212 |
| Exact raw-surface cohorts | 189 |
| Exact cohorts with multiple acquisition count bins and reserve | 41 |
| Stronger exact cohorts (zero plus ≥2 other acquisition bins and ≥2 reserve bins) | 7 |
| Largest acquisition-bin coverage in exact-surface cohorts | 8 distinct bins |

Normalized/supplied-layout groups gave 116 cohorts, 38 minimal multi-bin feasible and 8 stronger feasible. No exact or normalized cohort covered the entire supplied 0–10 count domain. In the 1,100 source-prefilter rows, computed literal membership included 55 zero-count scenes and at least one of every cardinality up to 10. Membership is computed from the independently checked complete object arrays under the supplied scope and literal filter, not from answers.

All 17,817 question rows matched previously exposed text in the exact prior exposure ledger. This is **development source evidence, not an independent English test**. The prefilter is only a lexical overapproximation, not evidence that the actual IDEA question grammar admits those sentences. A separate exact frozen-candidate syntax gate must test the eligible cohorts. No row selection, answer decoding, learner measurement, activation or English performance score has occurred in this step. Source bytes and hashed provenance registries remain private; only aggregate findings and authored scanner code are public.

## Exact follow-on syntax gate

All 41 previously fixed feasible exact-surface cohorts were evaluated once against the same frozen integrated question candidate, from one original acquisition occurrence per cohort; no reserve occurrence or answer field was decoded. All 41 requests completed with valid read-only protocol receipts and **zero conditional syntax proposals**: 38 no reusable exact lexical reading, three unsupported scope/token shape. No complete source scene projection or answer learning took place. This preserves the honest gap between a label-blind feasible cohort and an actual acquired grammatical construction.
