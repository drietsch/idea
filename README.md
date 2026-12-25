# IDEA — executable world model research

Experimental Rust-first research into acquiring and using mathematical and
linguistic knowledge without a conventional pretrained language model. The
architecture represents meaning as typed executable programs, a persistent
Grafeo concept graph, and explicit observation/counterexample evidence.

## Research boundary
This is a research prototype, not a general English-understanding system.
Counts may help choose informative experiments but do not determine the
truth conditions of executable concepts. Unknown or ambiguous meanings
can be reported as abstentions.

The initial source import contains the verified late-stage Rust research
engine (Phases 27–41), selected protocols, experiment scripts and reports.
Earlier research phases and complete evidence checkpoints are maintained
separately. Raw benchmark corpora, graph dumps, the cumulative exposure
ledger, and generated binaries are deliberately not included in this
source-only import. Refer to experiment protocols for data sources,
licenses, and the required inputs.

## Current milestone
Phase 41 uses a supplied recursive mathematical/linguistic grammar to
compile English into programs that call previously learned spatial
procedures from Grafeo. On 514 previously unexposed human-written NLVR
examples, 190 of 204 answered examples were correct (93.14% precision,
39.69% coverage). The formal grammar itself is still supplied; automatic
grammar acquisition and broader grounding remain open.

## Build
The Rust engine package is in Rust-Research. It was tested with Rust
1.101.0, using the checked-in dependency lockfile.

    cd Rust-Research
    cargo build --locked
    cargo test --locked

Run an individual experiment via the appropriate named Rust binary and
its matching protocol. Python scripts are independent research oracles,
dataset preparation, and verification tooling; the runtime engine is
Rust. No classic LLM is required.
