# A11 SQuALL / WikiTableQuestions source qualification

This report documents metadata-only preflight for a prospective human-language table-query diagnostic. **No article body, original HTML table, CSV/tagged table body, question, SQL annotation, gold label or candidate output has been retrieved.** An eligible metadata row is not a licensed or independent evaluation example.

The [official SQuALL annotation data](https://github.com/tzshi/squall/blob/ee6dda91eacafd5ee800eb3fdc5d3a6575dc47e7/README.md) and [underlying WikiTableQuestions release](https://github.com/ppasupat/WikiTableQuestions/tree/84dd647e7a2b47661e990c490d63b49d0b84c42a) explicitly grant CC BY-SA 4.0 for data. Those grants require separate consideration from the software licenses and historical Wikipedia source content. The original source groups, provenance, source-specific rights, and independence from prior exposures are all qualification gates.

## Actual fixed metadata gates

| Stage | Result |
|---|---:|
| Original WTQ attribution metadata paths | 2,108 |
| Unique metadata objects | 2,104 |
| Duplicate content families | 4 |
| R2 paths with provisionally consistent source metadata | 2,031 |
| R2 provisional source groups | 2,027 |
| R4 paths with consistent historical revision metadata | 1,615 |
| R4 provisional source groups with matching revision metadata | 1,613 |
| R5 paths with matching original archive-tree object identities | 1,615 |
| **Rights-qualified tables** | **0** |

The initial metadata census preserved every path and aliases even when several paths shared a byte object. A strict URL schema check initially withheld all records because the observed historical render form did not match the prospective parser. A separate exact-form correction recognized the bounded page ID/revision ID syntax, verified against the supplied metadata, and preserved the original audit, adverse cases and exposure baseline. It did not dereference an article URL or change the denominator.

The revision-metadata stage queried only fixed exact revision IDs and timestamp fields, along with current page identity information and one general site licensing notice. All 41 fixed revision metadata batches completed. The public site license linked to the official [CC BY-SA 4.0 English deed](https://creativecommons.org/licenses/by-sa/4.0/deed.en); a separate offline normalization accepted only the exact equivalent official deed URL and label. It did not make further requests or weaken adverse revision checks. There are 414 held provisional groups covering 416 paths, for reasons including current-title mismatch, redirect signal, missing revision and page-ID mismatch. These reasons can overlap.

Finally, an offline audit used the original pinned Git tree, with no stored content blobs, to map the source identities of the six corresponding archive artifact roles while preserving duplicate families and prior holds. Exact Git object identities are **not** evidence that the table has been independently extracted or that its content can be reused.

## Why source rights and extraction still need a separate phase

The current Wikimedia site licensing notice does not itself settle rights in a particular historical revision, imported material, third-party notices, private information, or non-text content. Wikimedia's [historical terms (2014–2023)](https://foundation.wikimedia.org/w/index.php?oldid=98524) and [earlier terms (2012–2014)](https://foundation.wikimedia.org/w/index.php?oldid=82013) and the original dataset grants must be applied to the relevant source materials.

Exact historical revision metadata identifies a revision; it does not certify the content or table produced by today's render of that revision. Historical templates and other dependencies can change. The original pinned WTQ archive and the original table extraction/transformation must be verified separately; a newly generated live historical page is not a substitute.

The next prospective qualification must distinguish:

1. Historical source and per-artifact license/attribution, including third-party exclusions.
2. Exact original archive/extraction identity, supported table schema, and complete source-group novelty.
3. Separately licensed question/annotation custody and independent gold execution against the exact table.
4. A frozen weight-free candidate producing a typed executable query from raw English, without access to gold answers or query labels.

No raw data has entered the actual IDEA application through this preflight. The native typed table interpreter is independently verified on authored finite fixtures, but this is not yet a human-English evaluation or a right to distribute an imported knowledge graph.
