# Flying hats pool slice

Implement the minimal hat-only flying-prop slice from `docs/reports/2026-12-18-flying-props-decomposition.md` and `docs/reports/2026-12-18-flying-hats-recipe.md`.

## Bundle behavior

- `At` spawn `c3:11284-11312`: when a hat is knocked, set `hatless`, emit `HatOff`, and add a record to the hat pool. RNG draws in exact order: xy speed `yt(110) * r * rng.range(0.7,1.3)`, knock rotation `d = 0.5*rng.signed()`, rotated velocity plus inherited half unit velocity, spin sign `|n|>0.2 ? sign(n) : (rng.next()<0.5 ? -1 : 1)` (rng only in fallback), spawn position z + radius*2.2 with size radius, vz `wt(300)*sqrt(r)*rng.range(0.8,1.2)`, spin `w*xt(14)*rng.range(0.6,1)`, shape/color/time. Verify exact formulas/constants against bundle source and current production; port also has a `hat_chance` gate in `sim/explosion.rs:183-194` which must stay and run before these draws.
- Pool `c3:2556-2609`: capacity 256 ring (`head`/`count`/`slot`, oldest-first), `add`, `clear`; no per-tick stored integration.
- Draw `c3:27135-27197`: analytic motion with age `e = time - r.time`, skip outside `0..=2`, gravity 900, ground height `0.35*size`, bounce restitution 0.3, fade last 0.6 s, two-pass draw (shadow pass + in-air hat pass, order at bundle `:25486,:25491`). Verify exact shadow/hat draw arithmetic and map shape id to existing headgear/Gear art or minimal exact equivalent; do not invent art. Read the recipe report's risks and resolve them from source/bundle.
- Production: new `sim/hat_pool.rs` (capacity ring + spawn record), `sim/world.rs` field/init, `sim/explosion.rs` spawn call in hat arm, `sim/snapshot_rebuild.rs` serialization/deserialization, `battle/effects/draw.rs` + writer and any draw wiring, `battle/effects/headgear.rs` reuse/mapping if exact. Verify all line numbers; keep <=200 lines per new file and avoid unnecessary growth in pre-existing files.
- RNG/digest: bundle consumes the draws above at hat knock; match draw order exactly inside the existing branch. Measure golden digest; if deterministic scenarios now consume these bundle draws, re-record only with dated attribution and measured need; never relax assertions. Snapshot roundtrip tests may need updating for new pool state.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch from freshly merged main after PR #189 lands; current PR #189 head is `9c0cef8`.
- Read both reports first and verify every cited line against current tree; flag any factual error in reports in your deliverable.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch any existing report/brief, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-flying-hats.md`.
- Do not implement peel fling, shared pool extras, oil ignite, WaterShock, deflect, `wild`, full alight, or other accepted divergence rows. Reagent/capture verification is coordinator-only; do not launch GUI.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix with hat pool, spawn, step/analytic motion, draw, snapshot roundtrip and existing explosion integration; exact bundle constants; no unrelated changes.
2. Deterministic tests in a new <=200-line module covering hat spawn pool record (position/velocity/spin/RNG draw order), ring capacity/clear, analytic gravity/bounce/fade/two-pass draw values if testable, snapshot roundtrip; existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against the pre-change base: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) wording; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37 unless report says row 58 moves (if moving counts, give exact measured before/after and script check).
5. Write `docs/reports/2026-12-18-flying-hats.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, RNG/golden digest finding, snapshot/capture notes, PARITY wording and scripted counts, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
