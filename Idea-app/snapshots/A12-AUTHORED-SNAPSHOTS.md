# A12 learned graph snapshots (separate authored fast-start seeds)

These reviewed Grafeo packages extend the existing 1,343-record synthetic runtime seed with executable authored learning histories. They do not contain a human corpus, external-world claims, private records, neural weights, correction records or heldout query writes. They are separate snapshots, not a merged knowledge graph.

| Package | Ready records | New authored evidence | Independent cold verification | ZIP SHA-256 |
|---|---:|---|---:|---|
| [Role acquisition v1](a12-role-authored-v1/idea-a12-role-authored-v1.zip) | 1,352 | 2 roots + 7 initial measurements | 7 queries | `e04bcb1f536027ad3e8e2dc22aeb70fa4afba5e242f07023b02cec4bfb4baf7d` |
| [Raw compositional acquisition v1](a12-raw-authored-v1/idea-a12-raw-authored-v1.zip) | 1,359 | 2 roots + 14 initial measurements | 180 queries | `63ebde5306732c9e0407676a801ec85733f0524d9ec2e68f31011ff2c83d8c3f` |

Each ZIP contains exactly `idea.grafeo`, `MANIFEST.json` and `README.md` (mode 0644). Both were freshly reacquired without corrective measurements, independently checked against all known authored training and query fixtures, and fully cold-verified after extraction. The role package was additionally replayed with the newer raw application binary, with identical full cold receipts and unchanged graph. The original seed remains unmodified.

Use compatible public source commit `747ecc410efc4f9a4217c7ba1f95e28c8b03c538`. Build the native IDEA executable using the checked-in lockfile. Download and unpack **one** ZIP to its own working directory, verify the physical digest in the manifest and run `idea idea.grafeo question-book` to verify its record count and logical Book digest. For role, use `a12-role-serve`; for raw, use `a12-raw-serve`. See the in-package README and the application result reports for the explicit bounded input contract. Make a separate copy before teaching or modifying a graph.

Do **not** merge these graphs, the original base, or lexical priors: the current learning routes deliberately invalidate authority after unrelated external-generation changes. Separate source priors and dependency-scoped revision remain later work.

Owner-authorized public snapshots; no additional license grant is stated. Existing third-party notices/terms remain applicable, and standard dependency licenses apply to the build.
