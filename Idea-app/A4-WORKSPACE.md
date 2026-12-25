# A4 — local learning workspace and full lexical pre-teaching

IDEA now has a live Rust-backed browser application, not a static mockup.
The workspace supports observing entities, bounded English questions,
interactive concept acquisition and activation, contextual membership,
conditional concept graph inspection and source/evidence lookup.

## Start locally

From the repository root, build and run:

```sh
cargo build --manifest-path Rust-Research/Cargo.toml --bin idea
Rust-Research/target/debug/idea /path/to/idea.grafeo web 8765
```

Open `http://127.0.0.1:8765` in your own browser. The service runs only
on the loopback interface and is not published to the internet. Use the
provided private checkpoint's `Idea-app/v4/idea.grafeo` for the integrated
learning state; its companion `idea.wordnet.grafeo` and
`idea.wordnet.LICENSE.txt` must stay beside it.

- **Ask:** select an observed world; see a supported response or an explicit
  unknown, an executable reading and provenance. Ask “What does cabin
  mean?” to retrieve pre-taught candidate lexical senses.
- **Observe:** add named entities with attributes, missing values, or
  import an explicit JSON observation; existing observations are immutable.
- **Teach:** name a concept and choose an observed world. Respond yes or no
  to the most informative requested example. Only a uniquely evidenced
  definition can be activated; evidence and derived conditional arrows
  persist in the actual graph.
- **Explore:** click a learned concept or implication to see the definition,
  certificate, and evidence provenance; provisional, stale or challenged
  relationships are not shown as active arrows.

The local HTTP interface checks loopback Host, same-origin requests and a
per-process session token; arbitrary filesystem access and corpus import
are not exposed to browser requests. An exclusive process lock serializes
cooperating database writers. The JSON protocol retains its durable
open/operation/close behavior. This is a local development interface,
not production security certification.

## Full WordNet pre-teaching

Use the original [Princeton WordNet 3.0 distribution](https://wordnet.princeton.edu/documentation/wnpkgs7wn)
(with original [license](https://wordnet.princeton.edu/license-and-commercial-use)).
The downloaded official package was checked to match the prior research
source SHA-256 `640db279c949a88f61f851dd54ebbb22d003f8b90b85267042ef85a3781d3a52`.

```sh
idea idea.grafeo wordnet-preteach /path/to/WordNet-3.0
idea idea.grafeo define cabin
idea idea.grafeo ask '' 'What does house mean?'
```

Imported and cold-verified against the original data:

| Lexical evidence | Count |
|---|---:|
| Normalized words / collocations | 147,806 |
| Synsets and glosses | 117,659 |
| Word-to-sense links | 206,941 |
| Typed semantic and lexical pointers | 377,592 |
| Morphological exception records | 5,947 |
| Verb frame records | 21,649 |

All pointer symbols and their lexical word indices are preserved. The
original license travels with the separately stored, read-only lexical
graph. An independent source parser verified aggregate counts, original
data file hashes, and resolved pointer targets. The graph importer then
compared every sense/gloss/frame record, membership, pointer and morphology
against the source on cold reopen. The app verifies the immutable lexical
graph file fingerprint before using it. Cold dictionary lookup retrieved
four candidate senses of cabin and fourteen of house; inflected houses
retrieved valid candidate senses; an unseen term was reported unknown.
An unlearned dog→animal concept relation remained unknown despite WordNet.

This is **pre-teaching lexical knowledge**, not proof of grounded meanings.
Definitions and examples provide context, and multiple dictionary senses
remain candidates until observations and feedback support the appropriate
meaning. No neural weights or conventional LLM calls.

Princeton University, WordNet (2006), Release 3.0; see the original license
and [recommended citation](https://wordnet.princeton.edu/citing-wordnet).

## Verification

Actual Chromium at desktop and phone-width: retrieved A3 hierarchy and
contextual membership, displayed live WordNet senses, created a new
observation from the browser, completed a four-feedback teaching lesson,
activated new conditional edges, reloaded and recovered the current graph,
and verified no phone-width horizontal overflow. No browser errors.
Local HTTP origin/token/host rejection, operation allowlist, persistence
and exclusive writer lock tests passed. 91 ordinary Rust tests and
the separately run A1/A2 prior regression (1,137 cases).

Keep the complete lexical graph, raw generated evidence and exposure
records private; public source contains only authored code and aggregate
results. No public deployment in this milestone. Next: independently
evaluate broader English on fresh human-authored language, with all
A1–A4 lexical and synthetic exposure deltas merged into the earlier ledger
before selecting test cases. Rust learning follows the English foundation.
