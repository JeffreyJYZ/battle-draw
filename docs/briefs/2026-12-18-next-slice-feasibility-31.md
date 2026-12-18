# Thirty-first residual slice feasibility

Read-only feasibility/decomposition audit while PR #188 (ice voice naming) is being implemented in the same tree; audio files (`voice.rs`, `names.rs`, `route.rs`, new audio test) may be mid-edit by the implementation lane. Do not touch them or report transient state there as defects; base your assessment on committed main `d4ad9e4` and current unchanged production files. Write only `docs/reports/2026-12-18-next-slice-feasibility-31.md`.

## Scope

Read `docs/reports/2026-12-18-next-slice-feasibility-30.md`, `docs/reports/2026-12-18-next-slice-feasibility-29.md`, prior decomposition reports, current `PARITY.md`, and relevant production/bundle data. Feasibility-30 found only one bounded slice left (ice voice names, being implemented now) and said larger phases remain: flying-props pool, wall ricochet Spark, Dragon/Giant deflect, `flinchAt`/duck, full alight, WaterShock (owner-blocked). Assess the cheapest larger phase concretely so the coordinator can dispatch it next without another round trip if no bounded slice remains after PR #188.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-31.md` (<=150 lines) with:

1. Confirm whether any bounded slice remains beyond ice voice names (audit briefly rather than assuming; if one exists list it first).
2. Ranked cheapest larger phases (at least flying-props pool and wall ricochet Spark; include any other concrete candidate): exact bundle lines and behaviour, exact production files/functions and line estimates, new tests needed, fail-on-old plan against `d4ad9e4`, render/capture needs, risks, blockers/owner gates.
3. One recommended next larger phase with file ownership split if it can be parallelized into disjoint lanes, line-cap estimate, proof requirements.
4. Facts coordinator must know; note any factual error found in feasibility-30.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-next-slice-feasibility-31.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#188.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
