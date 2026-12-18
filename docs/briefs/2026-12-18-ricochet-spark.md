# Wall ricochet Spark puff

Implement the cheapest larger phase recommended by `docs/reports/2026-12-18-next-slice-feasibility-31.md` and pinned by `docs/reports/2026-12-18-ricochet-spark-recipe.md`.

## Bundle behavior

- Emit site `c3:6410-6420`: wall ricochet branch (`z <= 1`) emits `Ricochet` sound size 0.6 at impact, then Spark puff via `at(...)` size 0.7 angle `atan2(-I, -N) + 0.9 * rng.signed()`. Verify exact impact point mapping (`w+N*z, L+I*z` vs port `to`), velocity components (`I`, `N`), and exact RNG draw order against current production; recipe report line 16 angle formula is marked uncertain and must be verified against bundle code and port RNG contract.
- `c3:11244-11253`: `puffs.add(x, y, angle, size, time, Spark)`; Spark kind 5 (`c3:11758`). Oil ignite roll is inert (no oil field) and skipped.
- Draw `c3:27027-27051`: Spark is NOT a star; it is yellow exit-spray writer (`writeExitSpray`), radius divisor r = 0.22 (`c3:27041`), colour `(255,214,90,255)` (`c3:25206`), Smoke sprite like Splash/Steam, life 0.22 (`age / 0.22`).
- Recipe production edits: `battle/effects/kinds.rs` (`Puff::Spark`, ALL 5, life 0.22, rgba yellow), `battle/effects/draw.rs` `puff_quads` spray arm, `sim/dust.rs` `DustKind::Spark`, `battle/effects/dust.rs` `from_sim` mapping, `sim/projectile_step.rs` ricochet branch. Verify all existing lines/functions; reuse existing spray writer; no new helper unless source requires it.
- RNG/digest: check whether adding the bundle's `rng.signed()` draw changes port RNG trajectories and golden digest. If bundle genuinely consumes that draw, match bundle draw order and re-record golden pin only with dated attribution + measured need; if port's RNG draw order differs, do not invent a new draw that breaks determinism — flag the exact evidence. Never relax assertions.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch from freshly merged main after PR #188 lands; current PR #188 head is `c77cdab`; merged #187 base is `d4ad9e4`.
- Read both reports first and verify every cited line against current tree; flag any factual error in reports in your deliverable.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed/new source/test file <=200 lines; avoid unnecessary growth in pre-existing over-cap files and list exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch any existing report/brief, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-ricochet-spark.md`.
- Do not implement oil ignite, WaterShock, flying props, deflect, `wild`, full alight, or other accepted divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix emitting one Spark puff at wall ricochet with verified bundle size/angle/RNG behavior and yellow spray rendering; no unrelated changes.
2. Deterministic tests in a new <=200-line module covering ricochet raises one Spark request at impact with size 0.7 and expected angle/RNG behavior, non-ricochet controls raise none, `Puff::Spark` life/rgba/ALL and spray draw path if testable; existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against the pre-change base: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) wording only; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-ricochet-spark.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, RNG/golden digest finding, PARITY wording and scripted counts, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
