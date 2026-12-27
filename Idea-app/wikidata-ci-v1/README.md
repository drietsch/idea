# IDEA Wikidata V1 exact verification, one-shot GitHub Actions proposal

This package is SOURCE ONLY, no actual dump or native actual receipt/census,
no private archive, no compiled binary, no secret, no private workspace paths.
The exact independent parser and Rust source/lock/fixture bytes are recovered
from the verified V1 authored sources. The public workflow is deliberately
unapproved at staging. No workflow has been pushed or run.

## Why this execution host

GitHub documentation gives standard public GitHub-hosted runners free and a
6-hour per-job cap:
- https://docs.github.com/en/actions/concepts/billing-and-usage
- https://docs.github.com/en/actions/reference/limits
- https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job

One standard Ubuntu 24.04 x64 ephemeral job, nominal public runner 14 GB disk,
16 GB memory, no persistent cloud or recovery promise. This replaces only host
of execution, not previous exact data/semantic rules. The original exact binary
requires GLIBC_2.39 and would probably be ABI-compatible, but embeds private
build paths; don't publish it. Instead rebuild original Rust source with locked
dependencies on exact rustc 1.101.0 commit + cargo version, no fallback. Exact
native binary hash will differ by location/toolchain build and is recorded.
If exact compiler/dependencies unavailable, no asset request. Test original
authored native fixture and independent exact prior receipt/census + 25 holds
before real source access. Full actual native regenerated census and receipts
must match prior provisional exact hash/size; independent full V1 replay with
unchanged parser must separately match each source record and exact receipt.
Do not infer actual hold reasons or candidates from old metadata.

## One-shot authorization and review

Proposed push workflow only on one non-force ref update on unique branch
idea-wikidata-v1-ci-r2-20261227-once, github.repository=drietsch/idea,
created=false, deleted=false, forced=false, before exact base
de3400135f4368c996efd7229b56af69fd01bc16, run_attempt=1. First create branch
at this exact main SHA (without this workflow), verify branch, then one
non-force expected-SHA update to separately reviewed child commit containing
these exact files. Subsequent updates cannot meet before/base, and branch
recreation/force/rerun is prohibited by external approval. No schedule, pull
requests, inputs, manual rerun or second branch. Root must review current
main/tree, existing workflow triggers, new branch/path absence, exact public
files and scope before any write. Source scope remains PENDING; contains only
prospective reviewed exposure boundary digest (not private ledger/examples)
and previous human baseline is unchanged. After explicit review only, root
sets authorization ROOT_REVIEWED_ONE_SHOT_CI_V1, recomputes source manifest
and embeds SHA in workflow, then reviews exact commit/tree and updates the
new branch once. No follow-on pushes/recreation/retry. GitHub docs confirm
GitHub App installation tokens can trigger events where GITHUB_TOKEN pushes
do not; exact connector REST update trigger is not yet demonstrated. If
workflow write permission or trigger missing, report blocker, not substitute
another trigger/provider without approval.

- https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow
- https://docs.github.com/en/webhooks/webhook-events-and-payloads

Whole job 350 minutes (<6h); toolchain/build bounded 12 minutes, checkout and
cleanup margin; actual wrapper WHOLE 330 min includes authored preflight, reception and native
7200s maximum. Independent max21600s is only a ceiling, bounded by the actual
remaining 330-min wrapper time; not a guaranteed allocation. Aggregate max
512MiB address-space policy during source work: supervisor soft RLIMIT_AS64MiB
(hard ceiling512MiB to permit child hard-limit setup), native224MiB and at most
one inherited bzip2 child224MiB, or independent448MiB (in-process bzip2) plus
supervisor64MiB. Exact old V1 native freeze retains 512MiB maximum field but
external per-process limits are stricter. Compiler-only preflight occurs
before source reception and is separately bounded; it is not raw custody.
The stricter actual policy may fail before completion on real data; authored
fixture and native-like inherited bzip2/independent cap tests passed.
Source reception one direct pinned official dated URI, 300s/25s socket/1MiB
chunks, SHA256/MD5/SHA1/size and independent disk reread, no redirect or retry.
5.2GB minimum free before reception, 3.7GB combined custody cap and 1.5GB live
reserve, fixed old record/decode/index/receipt/log quotas. Native and oracle
child stdout/stderr redirected to private temporary logs; wrapper checks
budget periodically and deletes temp tree. No cache or artifact upload,
no graph changes. On fail or timeout only stage numeric status, no partial
semantic claim. A canceled hosted runner may discard local files before
cleanup; it is deliberately not a persistence or external ACK claim.

R2 local ledger retains complete source-order census and exact global ID index,
74 sealed ranges, old exact full source/EOF/index/receipt hashes, and independent
aggregate diagnostics. In same ephemeral job no external Library ACK or
checkpoint retention, because completion is sole output; if VM interrupted no
final seal and no automatic rerun. Public final JSON whitelist: exact hashes,
total record count, fixed reason enum aggregate counts (all / held / held
English), complete exact independent and non-authority flags, GitHub run ID, attempt 1,
exact head/ref/base, source manifest hash and post-toolchain predownload free
bytes. No IDs, words,
glosses, native receipts, row paths, raw data, source content or artifact.
The source is licensed CC0-1.0 structured Lexeme namespace; separate later
lexical projection/rights/graph review still required, no world or human-English
competence inference. Exact official checksum and license metadata pins are
recorded in CI-SCOPE, with prior interrupted attempt history preserved outside
the public package.

## Local authored evidence / limitations

The unchanged recovered original executable (not included) ran the local
authored wrapper exactly: native census 26ac4e..., receipt dffcd9..., 8 rows,
25 hold occurrences, independent exact aggregate. Pending actual wrapper refused
both ordinary local environment and valid-looking authored branch creation
event. Exact-base update guard and three memory/event/leak test groups passed;
unique authored sentinel in fake raw child stdout, stderr error and temporary
checkpoint did not escape numeric-only failure output; private tree removed.
Workflow syntax/source inspection only; no real hosted runner execution,
no new compiler build here (fresh Dot cloud lacks cargo/rustc), no actual source
request. Scope must be reviewed before publishing. Actual hosted runtime and
toolchain availability not yet verified.
