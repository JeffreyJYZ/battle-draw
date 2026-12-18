# Grenadier Throw sound and named rows

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-26.md`, plus the Giant throw follow-on if the report verifies it as the same bounded `Event::Throw` fix with exact rows/emitter and shared files.

## Bundle behavior

- Report rank 1: Grenadier launch emits `Throw` at `c3:5080`, arming `grenade-pin` plus `throw` rows (`c3:7214-7216`, `:7529-7533`). Port `src/sim/attack_fire.rs:143-148` emits `Sfx::Launch` and plays one unnamed `shot-rifle` layer instead of two named Arrow layers. Fix routes `Event::Throw` with two gated rows; fail-on-old compiles against `97b50c3`.
- Verify exact bundle lines, row values, `Event::Throw`/voice/preset/gate wiring, Grenadier and Giant emitters, and affected tests in feasibility-26 report/source before editing; flag any factual error if the report is wrong.
- Report says Giant throw follow-on is separately ranked. Include it only if verified as the same bounded fix/path with exact citations; otherwise implement Grenadier and report the Giant blocker. WaterShock requires owner approval and stays deferred. Keep all unrelated events/presets/gains/rows and landed slices unchanged.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #183 base when ready; current source is PR #183 head `97b50c3`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-26.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old. Target may need a cold rebuild; allow enough timeout.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; `names.rs`/`route.rs`/`audio.rs` are already over 200 lines at HEAD, so keep growth minimal and record exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-26.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-grenadier-throw-sound.md`.
- Do not implement WaterShock count, wall Spark, deflect, `wild`, full alight, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix routing Grenadier launch through `Event::Throw` with verified `grenade-pin`/`throw` named gated rows and exact citations; include verified Giant throw follow-on only if same bounded path.
2. Deterministic tests in existing/new <=200-line test module covering Grenadier Throw event/voice/rows and controls (generic named/key assertions where needed for fail-on-old compile against `97b50c3`), plus any verified Giant case; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `97b50c3`: temporarily restore old Launch/unnamed behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed Throw routing/rows; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-grenadier-throw-sound.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
