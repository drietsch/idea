# Reviewed structural syntax evidence (no corpus text)

`A9Q-EWT-HOW-MANY-PATTERNS.json` contains the exact text-free aggregate from the prospectively specified audit of the previously exposed Universal Dependencies English-EWT r2.18 **TRAIN** annotations, commit `b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c`. It contains no raw source sentences, original document IDs, private typed packets, user content, semantic judgments or answer values. Support and provenance digests are retained for exact replay. See the [official source repository](https://github.com/UniversalDependencies/UD_English-EWT/tree/b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c) and the included original license.

The structural annotation/database-derived evidence is provided under CC BY-SA 4.0 with attribution to the Universal Dependencies English-EWT annotation team. Underlying source texts have separate rights and are not included. This artifact is a development syntax prior, not an independent English evaluation or a complete question grammar.

The current Rust application verifies the exact canonical digest and selects the ten explicitly reusable local patterns. To register the prior into an existing authorized disposable/restored IDEA graph, create the exact request JSON:

```sh
python - <<'PY' > /tmp/idea-a9q-local-prior-request.json
import json
from pathlib import Path
p = Path('Idea-app/a9q-source-evidence/A9Q-EWT-HOW-MANY-PATTERNS.json')
print(json.dumps({'aggregate': json.loads(p.read_bytes()), 'persist_prior': True}, separators=(',', ':')))
PY
idea /path/to/idea.grafeo a9q-local-question-prior-register /tmp/idea-a9q-local-prior-request.json
idea /path/to/idea.grafeo a9q-local-question-prior-status
```

Registration persists only reviewed partial syntax evidence. Full layout, lexical meaning, semantic scope and answers remain unverified. Keep public fast-start snapshots reviewed separately; do not export a private research graph wholesale.
