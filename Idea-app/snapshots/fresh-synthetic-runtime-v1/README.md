# IDEA fresh synthetic runtime seed

This is a small **1,343-record** Grafeo database with already acquired executable mathematical/temporal policies, not a backup of the entire private research graph or a human-language dataset. It uses no conventional model weights. All 104 G0 and 34 G2 training measurements were generated with reviewed authored synthetic inputs; evidence attestations are caller-supplied, not independently authenticated external sensors. All graph records and 551 immutable artifact payloads were independently reconstructed and the whole source-only graph closed. No raw corpus, participant data, old private graph record, neural weights, executable binary, or license-restricted dependency source is included. The separate v7j WordNet/lexical starter remains independently supported. Do not merge the two graph generations.

## Restore without training

Download this ZIP before checking out the exact compatible source; use its own working directory. Run from a shell with Rust/Cargo and unzip. Rebuild the released Rust source pinned to commit `62fc11b403441c09ab1de347d9304f52eb6bdd1e` (standard dependency licenses apply):

```sh
git clone https://github.com/drietsch/idea.git idea-source
cd idea-source
git checkout 62fc11b403441c09ab1de347d9304f52eb6bdd1e
cargo build --locked --release --manifest-path Rust-Research/Cargo.toml --bin idea
IDEA="$PWD/Rust-Research/target/release/idea"
# Replace the absolute path with the downloaded ZIP's actual location.
mkdir runtime-seed
unzip /absolute/path/to/idea-fresh-synthetic-runtime-seed.zip -d runtime-seed
DB="$PWD/runtime-seed/idea.grafeo"
sha256sum "$DB" # macOS: shasum -a 256 "$DB"
"$IDEA" "$DB" snapshot-audit
"$IDEA" "$DB" question-inventory
```

Expected file SHA256: `fa77862e59b5051ca850d7a75c29ce466f81cf9bd885928c9035e0265358a5f3`, 3,272,704 bytes. Expected logical Book SHA256: `dfc75fe2c81d30fa73082d6c2775c1dd93e416cded3d8ade239f43b83fc6b2b3`, 1,343 records. No extra graph sidecars or teaching needed for the bounded acquired policies. Keep the downloaded snapshot immutable and always use a copy when adding observations.

## Runnable verified, separately authored demonstration

The following new query-only scene is **not stored** in the release seed. It was independently authored and tested in the G3 native gate with warm verification and exact cold replay. It contains one ivory tile with occupancy true, false, true at the three declared ticks. Class/place aliases and all paired occupancy facts are supplied to A8, rather than inferred from the text. In a separate disposable copy:

```sh
cp "$DB" "$PWD/runtime-seed/demo.grafeo"
DEMO="$PWD/runtime-seed/demo.grafeo"
cat <<'JSON' | "$IDEA" "$DEMO" serve
{"ledger":"seed-g3-p00","op":"a9x-scene-ingest","request":{"attestation":"fresh authored synthetic runtime-seed scene; not externally authenticated sensor","cells":[{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-class-member","recipient":null,"theme":"seed-ivory-class","time":"a9x-manifest","world":"seed-g3-p00"},"extent":"WitnessedOccurrence","truth":"Positive"},{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-occupancy","recipient":null,"theme":"seed-east-site","time":"t0","world":"seed-g3-p00"},"extent":"WitnessedOccurrence","truth":"Positive"},{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-occupancy","recipient":null,"theme":"seed-other-site","time":"t0","world":"seed-g3-p00"},"extent":"FullNegativeCoverage","truth":"Negative"},{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-occupancy","recipient":null,"theme":"seed-east-site","time":"t1","world":"seed-g3-p00"},"extent":"FullNegativeCoverage","truth":"Negative"},{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-occupancy","recipient":null,"theme":"seed-other-site","time":"t1","world":"seed-g3-p00"},"extent":"WitnessedOccurrence","truth":"Positive"},{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-occupancy","recipient":null,"theme":"seed-east-site","time":"t2","world":"seed-g3-p00"},"extent":"WitnessedOccurrence","truth":"Positive"},{"event":{"agent":"seed-g3-p00-o0","predicate":"a9x-occupancy","recipient":null,"theme":"seed-other-site","time":"t2","world":"seed-g3-p00"},"extent":"FullNegativeCoverage","truth":"Negative"}],"manifest":{"aliases":[{"id":"seed-ivory-class","kind":"class","text":"ivory tile"},{"id":"seed-east-site","kind":"place","text":"east hall"},{"id":"seed-other-site","kind":"place","text":"west hall"}],"classes":["seed-ivory-class"],"objects":["seed-g3-p00-o0"],"places":["seed-east-site","seed-other-site"],"times":["t0","t1","t2"],"world":"seed-g3-p00"},"source":"seed-g3-p00-instrument"}}
JSON
cat > sample-question.json <<'JSON'
{"question":"Did each ivory tile return to the east hall?","scope":{"extent":{"kind":"point_ticks","ticks":["t0","t1","t2"]},"ledger":"seed-g3-p00","world":"seed-g3-p00"}}
JSON
"$IDEA" "$DEMO" question sample-question.json
```

Expected outcome: `status: conditional_executable_consensus`, `answer: true`, with complete current conditional proof/evidence receipt. The raw question is "Did each ivory tile return to the east hall?" This is an independently verified, limited authored simulator scenario, not an unrestricted English comprehension or real-world truth claim. The sample changes only demo.grafeo, not the clean seed.

## Bounded verification

G1: 3,060 exact procedure/world apply+verify pairs. G2: 10,638 point-frame, 17,730 point-factor and 4,284,720 interval finite authored outcomes; actual observation/cold/controls separately verified. G3: 64 measured native semantic and verification requests with exact raw authority and cold restoration (12 warm/current verify/cold questions each; 12 adverse smoke controls; two exact clarification scopes and genuine source/witness correction fail-closed controls). The packaged graph excludes every query-fixture, held-out and adverse record. The original acquisition and full audit logs remain private; the included manifest supplies their aggregate cryptographic commitments. The G3 smoke is not a full historical A10/A10b benchmark repetition; **no complete human English understanding, unrestricted syntax/lexical representation, real-world authentication, or autonomous Rust coding is demonstrated.**
