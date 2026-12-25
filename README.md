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
Phase 43 transfers the learned clause-binding policy and executable
spatial procedures into human-written questions over supplied CLEVR
scene graphs. Fourteen discrete lexical meanings were acquired from
grounded human answer feedback, three using earlier learned meanings.
On 4,610 strict novel human validation questions, 1,325/1,398
answered were correct (94.78% precision, 30.33% coverage). The
coverage gate missed, but learning the aliases yielded 573 additional
correct answers over the same no-learning comparator. All 108
relevant/irrelevant diagnostic scene interventions and 24 ambiguity
abstentions passed. This is bounded mathematical grounding, not
unrestricted English understanding.

Phase 42 verified a learned relative-clause binding policy on 2,072
fresh synthetic observations. Phase 41 uses a supplied recursive
grammar and remains 190/204 answered correct (93.14% precision,
39.69% coverage) on 514 previously unexposed human NLVR examples.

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
