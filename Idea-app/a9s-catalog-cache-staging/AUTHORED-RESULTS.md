# A9s checked catalogue index — isolated authored mechanics

**Result: 4/4 standalone synthetic native tests passed.** Not an actual
IDEA runtime integration or performance measurement. No original EWT
source, 347 MB private witness catalogue, new corpus, labels, database,
Cargo build, graph mutation, or actual application proposal was accessed.
The R1 full source and existing A9r runtime are unchanged.

Pretest protocol SHA bd3b4cea9ec7c9d3e96c4d67adbbd456a7239f8741e148f241c565e699da8213.
Exact prototype index.rs SHA 20e9bfe9076f9bee80d569611bb6bfdac40ee204a3a3144fba3417923a5752f9.
Exact authored_tests.rs SHA 8a77dbf84823c3d4f57132728a465454f5f6b19c5c6ebb955276a25921dcfa3e.
Both prototype and tests remained byte-identical to frozen pretest versions.
Only this result and protocol completion note were added afterward; no
test-conditioned acceptance change.

The standalone native_shim.rs contains the exact A9r typed catalog
structures and canonical fragment-body hash helper copied verbatim from
reference module SHA 57340d14efac6b47b8961fee41c18cec1906fe7593fd3560053e3cd1c40d1d87.
It is a synthetic test-only shim, not a second production catalog.
Shim SHA 092af54316a82afba693a33673d3fd6ea6f223bf56deabba7585774477da4ceb.
Direct rustc 1.101.0 (4fe83d837 2026-12-22), existing dependency rlibs
linked without rebuilding Cargo. Command source run_authored_native.sh.
Dependency SHA:
- serde 43db229dd5663e4cb30eb66c564a04ead12c1042de5bfefbe14dad082986fb07
- serde_json 99ae5504bc87f7e88c8170f8d68957d07d76cce25ddf6e1d62aafc2721dc264a
- sha2 7d482b885b3a3d7660dcc5b1937d2b6d8c73c070b8795b3079502cb525ba5946

Native test binary SHA d4d15d3abd6f732363cf7ca7885ee8639c205e4a4bd83a53696b5ed7225074c7.
Complete private log SHA f6d444c92188f433fe8efb20ee91e20bc30b5e145cafa68a5aaba9f242ad1b62.
One compile and one test execution, all four passed in 0.01 s reported
test time. The dead-code warnings are expected because the production
trusted graph registry/capability integration and cold loader call path
are deliberately not wired.

| Authored control group | Verdict |
|---|---|
| Complete mixed reusable/nonadmitting typed entries, exact digest, lost competitor, wrong reuse, malformed body, duplicate witness | Pass |
| Abstract slot support consistency and altered lemma diversity | Pass |
| Different graph/source/validator version/build, tampered full-audit pin, schema mismatch, synthetic full-source mint refused | Pass |
| Exact private synthetic index/source bytes, tampered bytes, owner-private mode, extra sidecar membership | Pass |

The standalone suite checks typed-index integrity and byte/mode helpers,
not creation of an actual trusted source replay capability, Grafeo registry
commit, actual full 43,352-body source index, or current application
performance. Those remain explicit future integration and comparative
evaluation gates in the preregistered protocol. Current source-sidecar
byte integrity is not a new replay of original source witness content;
the future index must remain bound to the exact full-replay receipt.
