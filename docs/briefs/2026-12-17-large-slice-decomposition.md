# Large residual slice decomposition

Design the smallest implementable phase from the remaining accepted PARITY divergences after PR #150 on merged main `8a0d1cd`, where `docs/reports/2026-12-17-next-slice-feasibility-3.md` found no bounded slice remains.

## Context

All remaining divergences are recorded in `PARITY.md` (124 rows; 81 match / 36 differs / 1 missing / 6 invented; accepted buckets 23 accepted divergence / 10 accepted by rule / 4 deliberate addition = 37; no "open" bucket). Known families include Barrel full trigger set (self-speed/ram momentum, burn, hp/landing fuses, oil), blast-flung peels, physical flying-hat pool, row 4 remaining (perch redirect, stuck arrow, oil, alight, cosmetic blind marker, away-fire), row 11 flock filters, row 28 oil/iceGrip/face-heading, row 36 pose channels, row 44 live meat ramp, row 75 opacity fade, row 78 bench, and Giant blind face SDF geometry/render channel.

## Task

Inspect the prior feasibility reports, `PARITY.md`, relevant production source, and local bundle data under `docs/research/`. Rank the remaining larger families by implementation cost and choose the cheapest one that can be landed as a self-contained phase in one implementation lane with:

- <=200 lines per changed/new source or test file (split modules freely)
- <=600 changed lines total production + tests preferred
- no invented assets, no weakening existing tests, no GUI launches
- real code-reachable behavior and deterministic tests, including an executable fail-on-old plan that compiles against HEAD where possible
- no unrelated infrastructure or cosmetic-only masking

If the cheapest family still exceeds one-phase size, decompose it into an ordered sequence of phases and specify phase 1 concretely (data structures, state ownership, production files/functions, exact bundle lines, tests, fail-on-old recipe, dependencies). State plainly any blocker if a phase cannot be verified without unavailable art or user action.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Write only `docs/reports/2026-12-17-large-slice-decomposition.md` (<=180 lines). Do not modify production, tests, PARITY, existing reports, or reviewed assets.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping test output, no `|| true`, no bare `true`, no sleep/polling loops, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only as needed; never modify or commit it.
- Flag any factual error found in existing reports or this brief.

## Deliverable

Write the report with:

1. Cost ranking table of remaining families (production files touched, state/infrastructure added, test plan, risk).
2. Recommended family and why it is the cheapest viable next improvement.
3. Concrete phase 1 design: exact bundle citations, production files/functions and state fields, behavior change, deterministic tests, fail-on-old recipe, file ownership, verification steps, and line-cap estimate.
4. Remaining phases outline or blockers for that family and for the rest.

Finish with the report path and concise summary. Do not run a gate or full test suite.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
