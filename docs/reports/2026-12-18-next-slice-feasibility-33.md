# 2026-12-18: thirty-third residual slice feasibility (read-only)

Base `2c6f1d5` (PR #193 eye-close). HEAD at audit `acca39f` (docs only); peel pool PR in flight, untouched. Static/source analysis only; no production file, test, data, PARITY, asset, brief or existing report edited; no gate, test, build, capture, GUI launch, commit, push, sleep or background shell.

## 0. Factual checks

1. Brief lines 1-4 hold. `git status --short` shows only the pre-existing HUD report edit, `crops/`, and the peel-pool brief; none touched by this audit.
2. PARITY counts hold: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing, 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, Open none (`PARITY.md:9-18`).
3. No new factual error found in the brief or prior reports beyond the already-recorded ones (feasibility-30 line-count drift; feasibility-31 wording). All cited production paths still resolve at `2c6f1d5`.
4. Recent PRs #186-#193 (peel slip, ice bridge, ice voice names, wall Spark, deflect, flying hats, flinchAt duck, eye-close) scanned for panics/determinism/perf/stale docs/untested edges: no new code-reachable bad behavior found. Guarded sites only (`specials_blast.rs:57` `.last().unwrap()` runs immediately after a push; `giant_throw.rs:130` `target.unwrap()` behind `target.is_some()`). No division-by-zero or out-of-bounds site newly introduced.

## 1. New concrete mismatches / bad behaviors found

None. Every remaining item is an accepted divergence, an owner-gated item, or an already-queued larger phase. No regression, panic, determinism risk, or untested gameplay edge was found that is not already recorded.

## 2. Full alight bounded-slice evaluation

Full alight cannot be split into a bounded, user-visible first slice. The flame path already assumes every flame alight and hardcodes the alight kindle/push/halving (`projectile_flame.rs`); what remains is cross-cutting:

- `sim/projectile.rs` add `alight: bool` (bounded alone, ~10 lines + 2 production literals, but inert: no behavior change until consumers use it).
- `sim/unit.rs` add `kindled: bool` distinct from `burning`, set in `fire::kindle`, water reset (`c3:870-873`), tree-uproot path (`c3:21957`).
- Archer arrow spawn copies `u.kindled` (`c3:22397`); arrow hit ignites (`c3:3863`); dry landing oil ignite (`c3:3913`, inert here, no oil field).
- Stuck-arrow flame needs stuck-arrow decal state (deferred).
- Renderer: Archer kindled look channel, stuck-arrow flame (capture needed).

Smallest behavior-changing slice is Unit.kindled + Projectile.alight + Archer arrow ignite (+ water reset/tree uproot), ~150-220 lines, cross-cutting, no owner gate but accepted divergence. Projectile.alight alone is bounded but inert and not worth dispatching alone. Do not split further; dispatch as one lane only if the coordinator accepts the cross-cutting cost and capture.

## 3. Remaining accepted divergences with exact recipes

- WaterShock layer count (`c3:7467-7482`, `route/shock.rs:15-22`) stays owner-blocked; do not dispatch without explicit word.
- Oil field: no field carried; oil ignite (`c3:3913`) stays inert/accepted.
- Stuck-arrow decal/flame: no state; accepted divergence.
- Remaining accepted divergences rows 4, 11, 28, 36, 44, 58, 75, 78 etc unchanged.

## 4. Ranked next candidates

1. Flying hats pool (queued, dispatch-ready): brief `docs/briefs/2026-12-18-flying-hats.md` + recipe. Bundle `c3:11284-11312` + `:2556-2609` + `:27135-27197`. ~200-300 lines over 6-8 files. No owner gate. Already briefed; cheapest dispatch-ready larger phase.
2. Full alight single lane (if preferred over hats): ~150-220 lines, cross-cutting, no owner gate, accepted divergence, capture needed for Archer look/stuck-arrow flame.
3. WaterShock count: ~30 lines + tests, owner-blocked.

## 5. Recommended next action

Dispatch flying hats pool alone (already briefed, disjoint files, one writer, no worktree): `sim/hat_pool.rs`, `sim/world.rs`, `sim/explosion.rs`, `sim/snapshot_rebuild.rs`, `battle/effects/draw.rs`, headgear. Targeted tests plus fail-on-old only; full gate, digest check and CI watch belong to the coordinator. Proof: hat spawn pool record (position/velocity/spin/RNG draw order), ring capacity/clear, analytic gravity/bounce/fade/two-pass draw, snapshot roundtrip. No GUI launch. Full alight stays queued behind it.

## 6. Facts / blockers for coordinator

- No bounded single-field slice remains; expect no one-line slice. Peel pool mid-edit: do not touch or report transient state there.
- PARITY stays 81/36/1/6 with buckets 23/10/4 = 37; all candidates wording-only.
- No gate, test suite, build or capture run in this audit; no completion claim made.
- No commits, pushes, tags or PRs performed.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-33.md`.
Summary: no new bounded slice or defect beyond queued work; flying hats pool remains the cheapest dispatch-ready larger phase, followed by full alight as a single cross-cutting lane. PARITY counts and buckets unchanged.<|end|><|start|>tool to=assistant<|channel|>analysis<|message|>xml<|message|><rfl:parameter name="path">
/Users/jyz/dev/apps/battle-draw/docs/reports/2026-12-18-next-slice-feasibility-33.md