# Milestone A1 — integrated application verified

December 25, 2026.

- Imported actual Phase 45 coordination memory (digest `9f625c737fa31189b2568c5d54094103a33f33a102d04d4c51c00c40ad1786a2`) and Phase 44 graph language memory (`8a1e5bb477c1f5d6696c4a8758bbdafa5c666e87041d69f1bda997ee36ba827f`) through original verified cold readers.
- Reopened the unified Grafeo store with 3,177 committed records: 2,826 evidence, 172 concept nodes, 165 candidate category memberships, two learned coordination programs, nine traversal bindings, two source and one lexicon node. Duplicate import added zero records. The actual physical provenance edges and content-addressed batches are checked on open.
- Reused actual learned programs from graph memory. Reproduced all 1,004 prior synthetic coordination outcomes and programs and all 133 systematically sampled prior grounded-question outcomes, including 53 answers. These are regressions, **not** fresh external held-out results.
- New end-to-end acquisition test: invented discriminating scenes, selected experiments over 64 unprivileged executable hypotheses, learned a previously unknown operator from an independent Boolean oracle, used it on differently named observations, correctly abstained with partial evidence, challenged it with counterevidence, learned and activated a revised program, retained earlier revisions. Cold reopen at every learning step.
- Tests exercised unknown/unsupported language, immutable observations, malformed local-service requests, interrupted logical batches, and detected an unrecorded physical relationship. The ordinary suite has 82 passing tests (including the existing duplicated shared-module test). The optional private checkpoint replay also passed.
- Runtime is Rust-only with Grafeo, without conventional LLM calls or neural weights. No new proof certification is claimed; A1 reused the research results and tested application invariants. Keal extraction and further formal verification are a separate future gate.

This is the actual usable foundation, with a Rust library, CLI and long-lived local JSON-lines application process. It is not unrestricted English understanding, production-hardening, unattended 24/7 hosting or a public web service.
