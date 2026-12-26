# IDEA graph snapshots

**Latest reviewed fast-start version: [v7j-public](v7j-public/README.md)**. The [verified direct ZIP](https://github.com/drietsch/idea/releases/download/graph-v7j-public/idea-graph-v7j-public.zip) is a 41.6 MB seed with 2,329 committed root records, preserving every v7h record and adding two controlled procedures, 29 simulator observations, two verified policies and three reusable typed definitions. All 66 cold checks passed, and the actual GitHub release ZIP was downloaded and restored to the exact logical graph. The manifest pins exact compatible Rust source separately from the transport tag. Earlier v7d, v7f, v7g and v7h releases remain unchanged.

Each public fast-start snapshot is a versioned set of native Grafeo files. It avoids retraining or reimporting the language priors. Both the single ZIP and its checked repository transport parts represent exactly the same bytes. This is a public seed, not the complete private laboratory/evaluation archive.

## Restore directly from a checkout

From the repository root, using Python 3 simply as the unpacker:

```sh
git worktree add --detach ../idea-v7j-source fa2929b607c3284bd076beb9cb012167861fb60c
python3 Idea-app/snapshots/restore.py Idea-app/snapshots/v7j-public/manifest.json ./idea-data
cargo build --manifest-path ../idea-v7j-source/Rust-Research/Cargo.toml --bin idea --locked
../idea-v7j-source/Rust-Research/target/debug/idea ./idea-data/idea.grafeo web 8765
```

Open http://127.0.0.1:8765. The restore helper supports the versioned ZIP or the five binary transport parts included in Git. It validates the full ZIP SHA-256, all part hashes, exact file inventory, every extracted file and safe relative paths. It refuses to overwrite an existing data directory. No model, source corpus or network access is needed for restore or runtime. The Rust build can download crate dependencies if not cached.

For the [single ZIP release](https://github.com/drietsch/idea/releases/tag/graph-v7j-public), download its ZIP and manifest together and run the same restore helper against that manifest. The checked-in parts are always the fallback, so the clone-and-restore path does not depend on a release or CI.

## Original v7d snapshot inventory

For the current inventory, see the [v7j manifest](v7j-public/manifest.json) and [release notes](v7j-public/README.md). The following describes the earlier v7d baseline.


- Grafeo 0.6.4; Rust 1.101.0 tested.
- 38,461,859 bytes compressed (36.7 MiB), 123,705,494 bytes restored (118.0 MiB), 17 files.
- 1,996 committed main-graph records.
- Princeton WordNet: 147,806 lexical forms and 117,659 dictionary senses.
- Historical Phase33 grammar and complete 31,870-pattern EWT syntax prior.
- 24,066 EWT lexical/morphology readings and 632 wrapper analyses.
- 4,796 PropBank complete observed roleset frames (1,192 verb lemmas), plus 6,828 partial observations.
- Actual derived coordination and traversal procedures, candidate categories, learned A3 concepts, scoped program, reading policies and reviewed synthetic learning/discourse examples.

The public lexical variant excludes 504 contact-like or risky lexical readings from the private 24,570-reading inventory; the remaining morphology and support are retained. The public main graph excludes detailed GQA scene/question/gold/category-evidence records (2,814), the private evaluation world, and private raw corpora and exposure ledgers. The source programs and abstract learned category/role information remain. The public main graph is rebuilt from committed records, never a partial deletion of the private database. Those exclusions preserve safe fast start rather than distributing an entire research environment.

The ZIP contains source-specific license notices, including EWT and PropBank CC BY-SA 4.0, Stanford SQuAD-derived aggregate policy attribution, SLOG/COGS MIT and Princeton WordNet terms. See the included NOTICE.md. These priors are not unrestricted English understanding or independently grounded world facts.

## Verification

The snapshot passed cold reload of the real app: full WordNet dictionary lookup, syntax and lexical priors, PropBank role graph, chart parse, acquired unfamiliar-name active/passive role parsing, learned concept implication, evidence/revision history, discourse and typed deduction, and reading-policy execution. A fresh archive restore and a part-only restore each reproduced the exact logical base graph fingerprint. The conservative lexical scanner found zero email-like, phone-like, URL-like or long (>100-byte) lexical fields in the public graph. This is not a universal anonymization guarantee.

The compatibility implementation accepts both the original privately retained EWT graph and the explicitly pinned filtered public variant. Existing private graph fingerprints and research boundaries remain unchanged. The 157 ordinary Rust tests passed.

The full archive SHA-256 and exact per-file checks are in [v7d-public/manifest.json](v7d-public/manifest.json).

## Future releases

Keep a separate working data directory. For a new public version, audit source provenance and data rights, use the offline public export commands against the reviewed logical digest, generate a fresh filtered lexical companion, verify each immutable licensed source, create a fresh DB and cold restore, then publish a new versioned archive. Do not overwrite or implicitly publish private research/checkpoint databases, user content, raw training or held-out corpora.

## Fresh synthetic runtime seed (A10b-compatible)

The separate [fresh synthetic runtime seed](fresh-synthetic-runtime-v1/README.md) contains 1,343 fully reviewed authored-synthetic committed records (431 KB ZIP), with five acquired temporal policy roots and reusable mathematical procedures. [Download the native Grafeo ZIP](fresh-synthetic-runtime-v1/idea-fresh-synthetic-runtime-seed.zip) and follow its pinned source instructions. Exact ZIP SHA-256 `53b281521dafea9aa4bedc3def584930466d7139a3bad5767e1670be8e1f9fdf`. Cold restoration, 3,060 G1 procedure checks, 4,313,088 G2 finite signatures, and 64 G3 actual semantic/read-only requests passed. This is not a newer version of the WordNet/lexical v7j graph; do not merge them. The full private learned graph and all actual test receipts remain separate.
