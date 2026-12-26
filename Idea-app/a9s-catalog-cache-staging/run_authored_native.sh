#!/usr/bin/env bash
# Standalone lightweight synthetic test, no Cargo/Store/graph/source access.
set -euo pipefail
p=Idea-app/a9s-catalog-cache-staging
mkdir -p "$p/private"
export PATH="$PWD/graph-tools/cargo/bin:$PATH" CARGO_HOME="$PWD/graph-tools/cargo" RUSTUP_HOME="$PWD/graph-tools/rustup"
mapfile -t dirs < <(find "$PWD/Rust-Research/target/debug/build" -type d -name out | sort)
flags=(); for d in "${dirs[@]}"; do flags+=( -L "dependency=$d" ); done
serde=$(find "$PWD/Rust-Research/target/debug/build" -name 'libserde-*.rlib' -print -quit)
json=$(find "$PWD/Rust-Research/target/debug/build" -name 'libserde_json-*.rlib' -print -quit)
sha=$(find "$PWD/Rust-Research/target/debug/build" -name 'libsha2-*.rlib' -print -quit)
{
 rustc --version
 sha256sum "$p/index.rs" "$p/authored_tests.rs" "$p/native_shim.rs" "$serde" "$json" "$sha"
 rustc --edition=2024 --test -C opt-level=0 -C debuginfo=0 --extern "serde=$serde" --extern "serde_json=$json" --extern "sha2=$sha" "${flags[@]}" "$p/native_shim.rs" -o "$p/private/a9s-index-tests"
 sha256sum "$p/private/a9s-index-tests"
 "$p/private/a9s-index-tests" --nocapture --test-threads=1
} > "$p/private/NATIVE-TEST-FINAL.log" 2>&1
grep -E '^(rustc 1|[0-9a-f]{64} |test index::|test result:|running [0-9]+ tests)' "$p/private/NATIVE-TEST-FINAL.log" | cut -c1-220
