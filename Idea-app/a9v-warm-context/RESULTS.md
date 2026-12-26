# Exact contextual warm smoke

On one previously exposed authored question, the exact prior A9u proof
binary and the refactored cold A9u binary returned identical complete
receipts. The warm contextual proposal's complete inner receipt is equal
to both, and the independent checker reran on proposal and replay. All
negative controls passed: busy lock, tampered receipt, stale generation,
same-length contextual-star byte mutation with restored mtime, lock inode
replacement, sticky invalidation after restoration, oversized line drain
and framing recovery, and nonallowlisted mutating operation refusal.
The disposable graph/companions and original graph/companions remained
byte/mode-identical. Source catalogs and raw receipts remain private.

Same-host serial observations (seconds):

| Operation | Cold | Warm |
|---|---:|---:|
| Prior exact A9u proposal | 14.301 | — |
| Current A9u proposal | 13.318 | 4.754 |
| Current A9u replay | 12.015 | 4.719 |
| Current startup and first status | — | 12.119 |
| Current already-open status (median of 3) | — | 1.234 |

One observed proposal/replay per comparator and three warm status
measurements (1.109, 1.239, 1.234 seconds). The observed proposal and
replay improvement relative to the refactored cold binary is 2.80× and
2.55× respectively. Startup validation remains a cost. No broad
performance gate, independent human-language evaluation, or semantic
understanding claim follows from this smoke. No new corpus was accessed.
