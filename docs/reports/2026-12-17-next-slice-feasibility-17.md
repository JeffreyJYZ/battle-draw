# 2026-12-17: seventeenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-17.md`. One tree, no worktree.
`HEAD` is `6cca0aa` on branch `fix/bounce-gain-fold`; `origin/main` is still `d290ee7` (#172), so
PR #173 is open. `git status --short` showed `M docs/reports/2026-12-14-hud-pass.md`,
`M docs/reports/2026-12-17-bounce-gain-fold.md`, `?? crops/` and the untracked brief; all left
untouched. `c3` = `docs/research/assets/c3e6031.pretty.js`. No source, test, data, PARITY, asset,
brief or existing report was edited; no gate, test, build, capture, commit or push was run.

## 0. Factual checks and errors found

1. Brief lines 3, 7 and 26 check out. `git log --oneline -6`, `git branch --show-current` and
   `git log --oneline origin/main -3` give the branch, `6cca0aa`, `d290ee7` and the ten named
   landings. `PARITY.md:11-18` still reports 124 rows, 81 match / 36 differs / 1 missing /
   6 invented; of the 37 differs-or-missing rows, 23 accepted divergence / 10 accepted by rule /
   4 deliberate additions, Open none. No count or bucket may move. `Projectile {` still occurs
   63 times in `src/`; the brief's line-11 count is current, not drifted.
2. **False test comment, same class as the `projectile_expire.rs` comment #173 fixed.**
   `src/audio/tests/emit_ranged.rs:56-58` says the bundle folds a wall ricochet's size into the
   arm's `l(...)` gain, "so our direct Hit route stays at its row volume and only the rate would
   carry it." `c3:7459-7462` is gain-only (`min(1, n + 0.2)` for `e < 0`, else `min(1, n)`);
   there is no `R(n)` rate in that arm. The claim that rate carries the size is wrong, and the
   comment treats an unfurled mismatch as intentional.
3. **Feasibility-16's "one bounded slice remains" verdict is stale, not wrong at its own HEAD.**
   #173 landed its rank 1. That report surveyed the arrow family's gains but never enumerated the
   two `Preset::Hit` direct arms or the `Steam` arm, so its closing claim no longer holds. Brief
   lines 11-12 inherit the narrow lead list; line 11's "any newly apparent bounded correctness
   mismatch" clause covers the new finding, but a reader of line 11 alone would miss it.
4. **PARITY.md:34 records the Bounce fold as landed while PR #173 is still open.** The fold is on
   the PR branch `fix/bounce-gain-fold` at `6cca0aa`, not on `origin/main` `d290ee7`. This is the
   repo's normal pre-merge documentation practice, not an error in a report, but the coordinator
   must not treat that PARITY text as proof of a merge.
5. `src/audio/route.rs` is 227 lines and `src/audio/tests/coverage.rs` 248 lines at HEAD, both
   over the repo's 200-line cap. The slice below does not introduce either overage and must not
   refactor either file for it.

## 1. Assessment

A bounded slice does remain. #173 folded the last `Bounce` gain, but three direct-preset arms in
the same switch table still route at gain 1 while the bundle gives them size-dependent gains:
`BulletHit` (`c3:7455-7458`), `Ricochet` (`c3:7459-7462`) and `Steam` (`c3:7483-7484`). All three
are emitted by reachable sim paths, the port already passes the bundle's exact size `n`, and
`plays_with` (`src/audio/route.rs:150-152`) or a `Layer::gain` builder carries the fold with no
new state, RNG draw, effect channel, asset or capture. The brush-conditional arms (`hop`, `hurt`,
`ignite`) already fold their gains (`src/audio/route/arms.rs:41-50`, `:56-74`, `:108-113`), so this
is the remaining direct-arm residue, not a new family. The larger leads stay infrastructure:
wall Spark needs a `DustKind` and a draw arm, deflect and a real `alight` field need a field on
all 63 `Projectile` literals, `flinchAt`/duck has no render consumer, and rows 75 and 78 are
accepted by rule.

## 2. Ranked next three candidate slices

### 1. Fold the two `Preset::Hit` direct arms (recommended; one job, one arm)

- Bundle: `c3:7455-7458` `BulletHit` gain `min(1.3, 0.6 + 0.4 * n)`; `c3:7459-7462` `Ricochet`
  gain `min(1, n + 0.2)` when `e < 0`, else `min(1, n)`. Body-hit magnitude is
  `f ? 0.5 : min(1.5, d / 30)` (`c3:6400-6406`); the wall ricochet passes `0.6` (`c3:6411`).
- Production: `src/audio/route.rs:162` is `BulletHit | Ricochet => self.plays(Preset::Hit)`, gain
  1. Split it into `BulletHit => self.plays_with(Preset::Hit, (0.6 + 0.4 * size).min(1.3), 1.0)`
  and `Ricochet => self.plays_with(Preset::Hit, (size + 0.2).min(1.0), 1.0)`. `Layer::of_event`
  (`route/layer.rs:46-56`) keeps `Key::Event`, so limiter identity, preset and audibility do not
  move. All three reachable emitters pass `Who::NONE` (`projectile_step.rs:77`, `:164`,
  `projectile_flame.rs:150`), so the bundle's `e < 0` branch is the law; no per-brush branch is
  needed today.
- Live change: a 15-damage body hit drops from gain 1 to 0.8; a 45-damage hit rises to 1.2;
  damage 30 stays 1.0. A wall ricochet drops from 1 to 0.8 and a shielded 15-damage bullet to
  0.7; a shielded bullet at damage 24 or more stays 1.0. Preset, key, HP, push, stun, hat, sim
  RNG and the golden digest are unchanged.
- Tests: add gain assertions to `src/audio/tests/route.rs` (145 lines, already wired in
  `src/audio/tests.rs`): `Event::BulletHit.route(Who::NONE, n, 0.0, 0.0).voices()[0].gain` for
  n = 0 (0.6), 0.5 (0.8), 1 (1.0), 1.5 (1.2); `Event::Ricochet` for 0.6 (0.8), 0.5 (0.7),
  1 (1.0). Read `Layer::gain`, never `last_voice()` jitter. Controls: `Shot`, `Bow`, `ArrowHit`,
  `HatOff`, `Bounce` keep their gains and presets; `Preset::Hit` and one audible layer persist.
  Update `src/audio/tests/emit_ranged.rs:56-71`: the wall bound becomes
  `in_level(gain(&m), 0.25, 0.8)` and its false comment is corrected. Keep `:37` at damage 30
  unchanged. `coverage.rs` and `names.rs` need no edit.
- Fail-on-old: **compiles against `6cca0aa`**. The test names no new symbol; `Event`,
  `Event::route`, `Who::NONE`, `voices()` and the `pub(crate)` `Layer::gain` all exist. Only the
  new gain assertions and the corrected wall bound go red; every control stays green.
- PARITY: row 80 (`PARITY.md:119`, `:175`) and its section-3 clone need `BulletHit` and
  `Ricochet` added to the folded-arm list; row 4's gain note is optional. No status, count or
  bucket moves.

### 2. Fold the `Steam` size gain

- `c3:7483-7484` names `steam` at gain `min(1.3, 0.5 + 0.5 * n)`. `src/audio/route.rs:183`
  routes it through `Named::new(Layer::new(Voice::Steam)).route(who)` at gain 1.
- Production: chain `.gain((0.5 + 0.5 * size).min(1.3))` on that layer. Reachable from
  `src/sim/projectile_flame.rs:110` at `18/26` (gain 0.846) and `src/sim/water_life.rs:90`.
- Tests: one gain assertion in `src/audio/tests/route.rs`; `src/audio/tests/names.rs:102` at n=1
  stays green because the bundle gain there is also 1. Fail-on-old compiles against `6cca0aa`.
- Smaller in diff but lower impact than rank 1; it is a clean serialization choice if the
  coordinator opens a second lane after rank 1 lands.

### 3. `HatOff` gain and delay (separate lane, not part of rank 1)

- `c3:7495-7496`: `hat-off` gain `min(1.2, 0.6 + 0.4 * n)`, rate 1, delay 0.08. `route.rs:163`
  keeps it on `plays(Preset::Arrow)` at gain 1, delay 0. `Layer::delay` exists
  (`route/layer.rs:82-85`) but `plays_with` has no delay argument, so this needs a helper or a
  `Named` arm that preserves `Key::Event(HatOff)` and `Preset::Arrow`.
- Reachable from `src/sim/bullet_hat_knock.rs:28` and `src/sim/explosion.rs:187`. The control at
  `src/audio/tests/route.rs:140-144` pins `HatOff` gain 1 and must be updated with a reason, not
  deleted. Row 80's "keeps the Arrow preset" wording stays true. Bigger than ranks 1-2 and must
  not ride in the same dispatch.

## 3. Recommendation

Dispatch **rank 1 alone**, as one lane: the two `Preset::Hit` arms from the same bundle table and
the same `route.rs:162` line. One writer owns `src/audio/route.rs` (one arm split into two),
`src/audio/tests/route.rs` (new gain group) and `src/audio/tests/emit_ranged.rs` (one bound and
its comment). No second writer, no worktree, no emitter change, no new `Sfx`, no `coverage.rs`
edit and no capture. Line-cap estimate: `route.rs` 227 -> 228 (pre-existing overage, unchanged
in kind), `tests/route.rs` 145 -> about 170, `emit_ranged.rs` 72 -> 73. Proof before any
completion claim: a pinned red-then-green log with only `route.rs` restored byte-identically for
red, an unpiped full gate log from the coordinator, and assertions that `Preset::Hit`, the
limiter key, `Shot`/`Bow`/`ArrowHit`/`HatOff`/`Bounce` gains, all emitter sizes, the drawn RNG
count and the golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- One lane, one job: keep rank 2 and rank 3 out of this dispatch. Ranks 1 and 2 both edit
  `route.rs`, so if a second lane is opened, queue it after rank 1 lands.
- Do not change the ring magnitudes. `projectile_step.rs:74` (0.6), `:157`/`:161` and
  `projectile_flame.rs:147` (`min(1.5, d/30)`) already equal the bundle's `n`; the fold belongs
  only in `route.rs`.
- Do not fold `Bow`, `BowDraw` (`c3:7463-7466`, gain 1), `HatOff`, `ArrowHit` or `Throw` here.
  `ArrowHit` also has a separate magnitude question: the port passes 1.0 at
  `projectile_step.rs:159` while the bundle's body-hit arm passes `f ? 0.5 : min(1.5, d/30)`
  (`c3:6404`), so it needs its own brief.
- The `in_level` change at `emit_ranged.rs:71` is a correction to a bundle constant, not a
  relaxation; `emit_ranged.rs:37` at damage 30 must stay green on both old and new trees.
- Do not split `route.rs` for its pre-existing 227-line overage; that is a broad rewrite.
- No gate, test, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-17.md`.
Summary: after #173 a bounded slice still exists, the `BulletHit` and `Ricochet` gain folds at
`c3:7455-7462` through the existing `plays_with` helper (`route.rs:150-152`). Factual corrections:
`emit_ranged.rs:56-58` wrongly says size rides on rate in a gain-only arm, feasibility-16's
"one slice remains" verdict is stale after #173, and PARITY.md:34 records the fold before the PR
has merged. The larger leads remain infrastructure.
