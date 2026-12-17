# 2026-12-18: eighteenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-18.md`. One tree, no worktree.
At the close of this audit `git rev-parse HEAD origin/main` both give `fde8993` on branch
`post-175` (PR #175, "Steam gain fold and HatOff gain plus 0.08 s delay"); `bf52983` is the
`bot/fix/audio-gain-batch` tip (HatOff commit) with parents `124d4d4` (Steam) and `be84ce3`
(#174). `c3` = `docs/research/assets/c3e6031.pretty.js`. No source, test, data, PARITY, asset,
brief or existing report was edited; no gate, test suite, build, capture, commit or push was run.

## 0. Factual checks and errors found

1. Brief line 26 checks out. `PARITY.md:11-18,22` gives 124 rows, 81 match / 36 differs / 1
   missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence / 10 accepted
   by rule / 4 deliberate additions, Open none. No count or bucket may move. Brief line 7 checks
   out: PARITY `:20-40` records every named landing through #175.
2. **Brief line 3 is stale about CI state.** It says "while PR #175 CI runs" and names `be84ce3`
   as merged main; PR #175 has since merged, so `origin/main` is `fde8993`. `bf52983` is still a
   valid full PR head (it contains the Steam and BulletHit/Ricochet folds), so fail-on-old against
   it remains the right recipe.
3. **The shared tree moved underneath this audit.** The first git call showed HEAD `07db6cf` on
   `main` and `origin/main` `be84ce3`; the tree was on `post-175` / `fde8993` by the time sources
   were read, and `AGENTS.md` was toggled twice by another session. All file:line citations below
   are at `fde8993`. The coordinator must re-check HEAD and `git status --short` before dispatch.
4. Feasibility-17's three recommendations all landed: ranks 1 and 2 as #174, rank 3 as #175
   (PARITY `:36-40`). Its "dispatch rank 1 alone" line is fully superseded. Its §0 item-2 false
   comment was fixed: `src/audio/tests/emit_ranged.rs:56-58` now correctly says the wall
   ricochet's size rides on gain (`min(1, n + 0.2)`), not on rate.
5. **Correction to feasibility-17's blocker note.** It says `ArrowHit`'s magnitude at
   `projectile_step.rs:159` "needs its own brief". That branch is dead in production:
   `step_one` dispatches every Archer-owned projectile to `arrow_path::step`
   (`projectile_step.rs:47-50`), so the shared step's `arrow(w, &p)` arm at `:158` is reached only
   by test-built projectiles. It is not a code-reachable candidate and is not ranked below.
6. `rg -o 'Projectile \{' src | wc -l` gives 63, matching brief line 11 and feasibility-17;
   feasibility-13's "57 literals" is stale at current HEAD. `Throw` has no sim emitter (catalog
   and tests only), and `Lightning`/`ChestBeat` have none either, so their bundle arms are not
   candidates. No other factual error was found.

## 1. Assessment

All leads named in brief lines 11-12 stay infrastructure: wall Spark needs a `DustKind` and a
draw arm; deflect needs a `wild` field across 63 `Projectile` literals; `flinchAt`/duck has no
render consumer; the full `alight` field and arrow kindled path need that same field plus a draw
channel; rows 28/36/44/58/75/78 lack a write path, a published channel, or are accepted by rule.

Two new bounded audio mismatches are live. The direct `ArrowHit` arm still routes at gain 1
although the bundle folds its size, and the small `Splash` arm never applies the bundle's
brush-conditioned silence. Both are code-reachable, need no new state or asset, and have a
fail-on-old test that compiles against `bf52983`. A bounded slice does remain.

## 2. Ranked next three candidate slices

### 1. Fold the `ArrowHit` size gain (recommended)

- Bundle: `c3:7525-7528` names `arrow-hit` at `min(1, n + 0.3)`, or `hit-solid` at `0.8` when
  `T(e)` is true. Every sim emitter passes `Who::NONE`, so the non-prop law applies:
  `projectile_arrow.rs:84` body hit at size 1.0, `:101` prop hit at 1.0, `:117` dry landing at
  0.5 (`DRY_LANDING_SIZE`, `:30`), `projectile_expire.rs:86` expiry at 0.5. The bundle's own
  arrow arm confirms those sizes (`c3:3898-3904` passes 1, `c3:3908` passes 0.5).
- Production: `src/audio/route.rs:166` splits `ArrowHit` out of `Bow | BowDraw | ArrowHit |
  Throw` into `self.plays_with(Preset::Arrow, (size + 0.3).min(1.0), 1.0)`. Keep the other three
  on `plays(Preset::Arrow)` at gain 1 (`c3:7463-7466`, `:7529-7533`, and `Throw` has no emitter).
  Do not add the `T(e)`/`hit-solid` branch: no emitter sets `who.prop`. `Layer::of_event`
  (`route/layer.rs:46-56`) keeps `Key::Event(ArrowHit)` and `Preset::Arrow`.
- Live change: a dry landing or an expired arrow starts at gain 0.8 instead of 1; a body or prop
  hit at size 1.0 is unchanged. Preset, limiter key, audibility, emitter sizes, sim RNG and the
  golden digest do not move.
- Tests: add a new `src/audio/tests/arrowhit_gain.rs` (wired in `src/audio/tests.rs` as the
  `hatoff_gain_delay.rs` and `steam_gain.rs` modules are) pinning `n` = 0, 0.5, 1.0, 1.5 to gains
  0.3, 0.8, 1.0, 1.0 and `Preset::Arrow`/`Key::Event(ArrowHit)`; remove `ArrowHit` from the three
  gain-1 control lists at `tests/route.rs:142-145`, `:179-187` and
  `tests/hatoff_gain_delay.rs:62-73`, and from `tests/steam_gain.rs:38-48`. Check
  `tests/emit_ranged.rs:53`: a body hit at size 1.0 stays in `in_level(gain, 0.20, 1.0)`, but a
  dry landing at 0.5 needs `in_level(gain, 0.20, 0.8)` because `Preset::Arrow` volume is 0.20.
- Fail-on-old: **compiles against `bf52983`**. The test names no new symbol; `Event`,
  `Event::route`, `Who::NONE`, `voices()` and `pub(crate) Layer::gain` all exist there. Only the
  new gain assertions and any corrected emitter bound go red; `Bow`, `Shot`, `Bounce`, `HatOff`,
  `BulletHit`, `Ricochet` and `Steam` controls stay green.
- PARITY: row 80 (`PARITY.md:125`, `:181`) needs `min(1, n + 0.3)` added to its folded-arm list;
  row 4's gain note is optional. No status, count or bucket moves.

### 2. Silence small `Splash` for the bundle's brush set

- Bundle: `c3:7663-7670` returns `[]` when `n <= 1.2` and `e >= 0` and `E(e) || k(e) > 0 ||
  A(e) || S(e)`, with `E` = people minus Cavalry/Ninja (`:7392-7394`), `k` = Giant/Boar/Dragon
  (`:7370-7375`), `A` = Cavalry/Horse/ApeCavalry (`:7377-7385`), `S` = Ape (`:7386-7388`).
- Production: `src/audio/route.rs:177-185` always plays the small `splash` layer. Reachable with
  a known brush from `sim/toss.rs:137-138` (landing), `sim/water_life.rs:128-135` (wake) and
  `sim/attack.rs:104-106` (Piranha bite); `sim/projectile_arrow.rs:115` and
  `sim/terrain_peel.rs:28` pass `Who::NONE` and stay audible. Add one brush-set helper in
  `route.rs` or `audio/source.rs` and an early `Route::silent(Preset::Splash)` in the small arm.
- Live change: a Soldier, Giant, Ape, Boar, Cavalry or Dragon landing or wading in water no
  longer starts a splash voice at size <= 1.2; Piranha, Slime, Rat and `n > 1.2` are unchanged.
- Tests: add cases to `src/audio/tests/route.rs` using `Who::new(Brush::Soldier)` and the four
  other set brushes at `n = 0.6`, plus audible controls for `Brush::Piranha`, `Who::NONE` and
  `n = 1.3`. Fail-on-old compiles against `bf52983` (`Who::new`, `Brush`, `Route::silent` exist).
- PARITY row 80 wording only. Larger than rank 1 by one brush-set helper; queue after rank 1,
  since both edit `route.rs`.

### 3. Fold the `Ui` rate jitter

- Bundle: `c3:8121-8136` plays `ui` at `gain 1, rate 1 + 0.12 * (2 * Math.random() - 1)`.
- Production: `src/audio/route.rs:216` uses `plays(Preset::Ui)`, which fixes rate at 1;
  `Sfx::UiClick` maps to `Event::Ui` (`audio/catalog.rs:105`) and is emitted by the UI code.
  Use `plays_with(Preset::Ui, 1.0, 1.0 + 0.12 * (2.0 * random - 1.0))`.
- Live change: a menu click's playback rate varies over 0.88..1.12 instead of a fixed 1.
- Tests: one `route.rs` assertion at `random` = 0, 0.5, 1; fail-on-old compiles against `bf52983`.
- Caveat: the bundle calls `Math.random()` inside `ui()` directly, while the port's `random`
  argument is the event ring's draw (`c3:8160`). The mapping is an approximation, so the
  coordinator must accept that provenance before dispatch. This is the smallest of the three
  in code but the weakest bundle match.

## 3. Recommendation

Dispatch **rank 1 alone**, one lane. One writer owns `src/audio/route.rs:166`, a new
`src/audio/tests/arrowhit_gain.rs`, and four short control-list edits in `src/audio/tests/route.rs`,
`src/audio/tests/hatoff_gain_delay.rs`, `src/audio/tests/steam_gain.rs` and
`src/audio/tests/emit_ranged.rs`. No second writer, no worktree, no emitter change, no new `Sfx`,
no `coverage.rs`/`names.rs` edit and no capture.

Line-cap estimate: `route.rs` 236 -> 237 (pre-existing overage, unchanged in kind; do not split
it for this), `tests/route.rs` 192 -> 190, `hatoff_gain_delay.rs` 77 -> 76, `steam_gain.rs` 49 ->
48, new test about 45 lines. Proof before any completion claim: a pinned red-then-green log with
only `route.rs` restored byte-identically for red, an unpiped full gate log from the coordinator,
and assertions that `Preset::Arrow`, `Key::Event(ArrowHit)`, audibility, all emitter sizes, the
seven named control gains, sim RNG and the golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- One lane, one job. Ranks 2 and 3 both edit `route.rs`; queue them after rank 1 lands.
- Do not add the bundle's `T(e)`/`hit-solid` branch: no sim emitter passes `who.prop` for
  `ArrowHit`, so it would be unreachable code.
- Do not change any emitter magnitude. `projectile_arrow.rs:86,102,122` and
  `projectile_expire.rs:87` already equal `c3:3898-3904` and `:3908`; the fold belongs only in
  `route.rs`. Do not revive the dead `projectile_step.rs:159` branch.
- PARITY rows 4 and 80 get wording only. Counts stay 81 match / 36 differs / 1 missing / 6
  invented; buckets 23/10/4 with Open none.
- The checkout is shared and moved during this audit. Confirm HEAD, branch and `git status --short`
  at dispatch time, and never let a lane write another lane's files.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-18.md`.
Summary: a bounded slice remains. The cheapest is the `ArrowHit` gain fold (`c3:7525-7528`) at
`route.rs:166` through the existing `plays_with` helper, with a fail-on-old test that compiles
against `bf52983`. Two further bounded audio mismatches are ranked: the `Splash` brush silence
(`c3:7663-7670`) and the `Ui` rate jitter (`c3:8121-8136`, approximate provenance). All previously
named larger leads stay infrastructure. Factual corrections: brief line 3's "PR #175 CI runs" is
stale (#175 merged to `fde8993`), feasibility-17's ranks are all landed and its false-comment
finding is fixed, its `ArrowHit` magnitude blocker is dead production code, and feasibility-13's
57-literal count is stale against the current 63.
