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
Phase 42 learns one shared relative-clause binding policy from grounded
feedback, instead of receiving the policy. Seven active inquiries and
640 independent training checks select a rule from a supplied finite
typed grammar hypothesis language. All 2,072 fresh synthetic scene
examples were correct, including 112 genuinely unknown scenes and 24
contrast cases. The actual prior mathematical relation programs are
reused from Grafeo. This demonstrates narrow evidence-driven rule
acquisition, not unrestricted English learning. Phase 41's human
NLVR evaluation remains 190/204 answered correct (93.14% precision,
39.69% coverage) on 514 previously unexposed examples.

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
