#!/usr/bin/env bash
# Exact compiler and locked dependency graph; never fall back to another toolchain.
set -euo pipefail
umask 077
cd "$(dirname "$0")"
# Verify actual manifest under native directory; ignore-missing prohibited here.
(cd native && sha256sum -c ../NATIVE-SOURCE-MANIFEST.sha256 >/dev/null)
rustup toolchain install 1.101.0 --profile minimal
rustc +1.101.0 -Vv | grep -Fx 'commit-hash: 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25'
cargo +1.101.0 --version | grep -Fx 'cargo 1.101.0 (6b5fa4792 2026-12-16)'
(cd native/harness && cargo +1.101.0 test --locked && cargo +1.101.0 build --locked)
(cd native && sha256sum -c ../NATIVE-SOURCE-MANIFEST.sha256 >/dev/null)
