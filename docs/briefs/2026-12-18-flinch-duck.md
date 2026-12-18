# Near-miss flinchAt and render duck

Implement the bounded slice pinned by `docs/reports/2026-12-18-flinch-duck-recipe.md` (feasibility-31 section 1.4 corrected).

## Bundle behavior

- Setter `tt` (`c3:11228-11235`): near-miss morale suppression subtracts morale suppression and stamps `flinchAt = time`. Trigger is near-miss band only (`c3:6335-6338`, already ported in `src/sim/bullet_near_miss.rs:56-64`); direct-hit shock `c3:11018` (`damage.rs`) sets no flinchAt.
- Consumer `c3:24198-24207`: per unit frame `Et = time - flinchAt`; `duck = isMelee(brush) && flinchAt > 0 && Et >= 0 && Et < 0.61 ? (Et < 0.06 ? Et/0.06 : 1 - clamp((Et - 0.06 - 0.15)/0.4)) : 0`. Constants 0.06 (`c3:23778`), window 0.61, clamp `V`. Duck drives render sizeY `gt * (1 - 0.5 * duck)` and eye close (`closed`/`shut`) in the same draw pass; no movement goal, sound or UI beyond animation.
- Production recipe: `src/sim/unit.rs` add `pub flinch_at: f32` near morale and init 0.0 in `unit_mk.rs`; `src/sim/bullet_near_miss.rs` stamp `u.flinch_at = w.time` in the charged loop beside morale subtraction; publish to `src/sim/snapshot_motion.rs` as `flinch_at` (avoid adding to exhaustive `SnapUnit` literals if risk; verify current structures) from `src/sim/snapshot_rebuild.rs`; renderer compute duck from flinch_at/time/melee def flag and apply exact sizeY/eye formula. Verify all current line numbers against tree and bundle; flag any factual error in recipe report. Confirm `step_move.rs` needs no duck goal; do not add one.
- RNG/golden: no draw-order change in setup; if snapshot motion serialization changes determinism digest, measure exact before/after and re-record only with dated attribution/measured need; never relax assertions. Existing near-miss tests must stay green without relaxation.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch from freshly merged main after PR #191 lands; current PR #191 head is `136642f`.
- Read the recipe report first and verify every cited line against current tree; flag any factual error in reports.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed/new source/test file <=200 lines; avoid unnecessary growth in pre-existing over-cap files and list exact lines; move helpers into new modules if a file would cross 200.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch any existing report/brief, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-flinch-duck.md`.
- Do not implement peel fling, full alight, oil ignite, WaterShock, stuck-arrow flame, or other accepted divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. Coordinator runs gates in main session.

## Deliverable

1. Minimal production fix stamping flinchAt on near-miss suppression, publishing motion state, computing exact duck render formula, and applying sizeY/eye duck pose; no unrelated changes.
2. Deterministic tests in a new <=200-line module covering near-miss stamps flinch_at==time, direct-hit shock does not, expiry at 0.61 s, duck curve values at Et=0, 0.06, 0.21, 0.609 and melee/non-melee/zero-time controls; existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against pre-change base: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) wording only; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37 unless measured move (give before/after).
5. Write `docs/reports/2026-12-18-flinch-duck.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, RNG/golden digest finding, render/capture note (capture is coordinator-only; do not launch GUI), PARITY wording and scripted counts, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
