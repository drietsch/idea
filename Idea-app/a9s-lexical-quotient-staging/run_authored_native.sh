#!/usr/bin/env bash
# Standalone lightweight source-only test, no Cargo invocation or graph access.
set -euo pipefail
p=Idea-app/a9s-lexical-quotient-staging
mkdir -p "$p/private"
export PATH="$PWD/graph-tools/cargo/bin:$PATH" CARGO_HOME="$PWD/graph-tools/cargo" RUSTUP_HOME="$PWD/graph-tools/rustup"
mapfile -t dirs < <(find "$PWD/Rust-Research/target/debug/build" -type d -name out | sort)
flags=(); for d in "${dirs[@]}"; do flags+=( -L "dependency=$d" ); done
serde=$(find "$PWD/Rust-Research/target/debug/build" -name 'libserde_json-*.rlib' -print -quit)
sha=$(find "$PWD/Rust-Research/target/debug/build" -name 'libsha2-*.rlib' -print -quit)
{
 rustc --version
 sha256sum "$p/a9s_lexical_quotient.rs" "$serde" "$sha"
 printf '%q ' rustc --edition=2021 --test -C opt-level=0 -C debuginfo=0 --extern "serde_json=$serde" --extern "sha2=$sha" "${flags[@]}" "$p/a9s_lexical_quotient.rs" -o "$p/private/a9s-quotient-tests"; printf '\n'
 rustc --edition=2021 --test -C opt-level=0 -C debuginfo=0 --extern "serde_json=$serde" --extern "sha2=$sha" "${flags[@]}" "$p/a9s_lexical_quotient.rs" -o "$p/private/a9s-quotient-tests"
 sha256sum "$p/private/a9s-quotient-tests"
 "$p/private/a9s-quotient-tests" --nocapture --test-threads=1
} > "$p/private/NATIVE-TEST-FINAL.log" 2>&1
# Return only test verdicts; complete synthetic fixture outputs remain private.
grep -E '^(rustc 1|[0-9a-f]{64} |test tests::|test result:|running [0-9]+ tests)' "$p/private/NATIVE-TEST-FINAL.log" | cut -c1-220
