# Independent audit correction after the frozen A9y run

The original candidate, application implementation, teacher, actual evaluation, frozen independent audit source and actual RPC outputs were not changed. The original audit had passed all pre-control model, source, typed and observed query checks, but rejected a later valid revised scene as stale. It treated every accepted A8 mutation as a permanently unsuitable scene, rather than independently reconstructing a current complete scene with new observation identity.

The driver had corrected the class-membership record to a complete negative, which left an empty restrictor. The revised receipt was a refusal, with no answer. The supplemental independent checker reconstructs both the old and current A8 records, independently checks the exact new artifact digest, source, scope, revision and supersession, reprojects the active scene and verifies the revised empty restrictor and receipt. It also checks separately that an unsuperseded conflicting observation does not produce a valid projection. This is a checker-only correction after the frozen application run; no previously exposed output was used to change the learner, candidate, denominator, teacher or driver.

Run the corrected checker on the unchanged private actual evaluation directory:

```sh
python3 Idea-app/a9y-audit-remediation/postaudit.py RUN_OUTPUT
```

The corrected full replay passed: 17,730 exact typed cases, 20 actual observed cases plus 20 cold receipts, 32 prior scenes, all 26 main controls and the three separate ambiguity/teaching/procedure branches. It independently reconstructed both A8 mutation histories. Human language competence and external-world source authenticity were not established.

Original frozen audit SHA-256: `c60472320a65f79f19d185ccab289a69426f9fef5bd67675fc76896ebb76475a`.

Supplemental audit SHA-256: `0abfc2bd4390becdaa483ea3789b9faed6307b7f7df7de88595f08a60ab7f15d`.

Unchanged main actual RPC log SHA-256: `9802c15e3c237d86c0c9a1c12d5691af69ada065e705e79058646fe0efb103dc`.

Corrected independent audit result SHA-256: `5aabc0d371349e0bfecd940fde292e1207c2d21aa52efb5f5da9abd8cd73fd27`.

Only authored checker source and aggregate results are public; actual records and learned graph are private.
