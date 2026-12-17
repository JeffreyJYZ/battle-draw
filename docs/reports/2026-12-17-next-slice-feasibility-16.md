# 2026-12-17: sixteenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-16.md`. One tree, no worktree.
HEAD `3902e63` (PR #172, grenade bounce sound) on branch `fix/grenade-bounce-sound`; `e1e986b`
is the docs-only feasibility-15 commit one behind it. `git status --short` showed `M
docs/reports/2026-12-14-hud-pass.md`, `?? crops/` and the untracked brief; all left untouched.
`c3` = `docs/research/assets/c3e6031.pretty.js`. No source, test, data, PARITY, asset, brief or
existing report was touched; no gate, test suite, build, capture, commit or push was run.

## 0. Factual checks and errors found

1. Brief lines 3, 7 and 26 check out. The ten PRs #163-#172 and the ten named landings match
   `git log --oneline -11` and `PARITY.md:20-32`. `PARITY.md:11-22` still reports 124 rows, 81
   match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted
   divergence / 10 accepted by the rule / 4 deliberate additions, Open none. No count or bucket
   may move.
2. **Production comment is false.** `src/sim/projectile_expire.rs:16-17` says "routing folds the
   voice's `0.25 + 0.75 * min(1, n)` gain". `src/audio/route.rs:163` routes `Bounce` through
   `self.plays(Preset::Arrow)`, which constructs the layer at gain 1 (`route.rs:142-144`). No fold
   happens. This is the residual, and the comment actively misleads a future reader.
3. **Prior report wording is wrong.** `docs/reports/2026-12-17-grenade-bounce-sound.md` §0.5 calls
   the gain residual "the existing preset/gain choice (row 80)". Row 80 (`PARITY.md:117`) instead
   states that direct-preset arms *now* fold gain and `R(n)` rate at construction; the mechanism
   exists at `route.rs:150-152` (`plays_with`) and is used by Splash, IceCrack, IceBreak, Explosion,
   Tongue, Flop and Land (`route.rs:170-200`). This is an incomplete fold, not an accepted choice.
   No test was relaxed, but the wording would stop a lane from fixing it.
4. **Count drift, not a fresh error.** Feasibility-15's "61 `Projectile` literals" is now 63
   (`rg -o 'Projectile \{' src | wc -l`); #172 added two test literals. Brief line 11 already says
   "report previously said 61", so the brief is self-consistent. Deflect still needs `wild` on 63.
5. **Stale PARITY row 80 detail.** The row says "no `Sfx` reaches them ... `hat-off` still shares
   Arrow", but #170 emits `Sfx::HatOff` (`src/sim/bullet_hat_knock.rs:28`) and
   `src/audio/catalog.rs:114` maps it. Arrow is still the preset, so the family choice holds; the
   "no `Sfx` reaches them" reason does not. Its own bundle gain/delay (`c3:7496`) is a separate
   slice, not part of the Bounce fix.
6. `src/audio/route.rs` is already 225 lines, over the repo's 200-line cap, at HEAD. A one-line
   gain arm takes it to 227. The fix does not introduce the overage and no lane should refactor
   the file in this slice.

## 1. Assessment

One bounded, code-reachable correctness slice remains: the `Event::Bounce` gain fold. The ring
stores the raw magnitude `n` (`grenade_bounce_sound_tests.rs:69`, `:98`), `Event::route` receives
it as `size` (`src/audio/mixer/play.rs:43-51`, `src/audio/events.rs:103`) and the mixer applies
`Layer::gain` (`src/audio/mixer/play.rs:108`), but `Bounce` is still on the gain-1 `plays` arm.
Folding the bundle's `0.25 + 0.75 * min(1, n)` (`c3:7497-7498`) through the existing `plays_with`
helper is one production line plus a route test. No new state, asset, RNG, pool, draw channel or
capture. Wall ricochet Spark, deflect, the full `alight` field and the duck render channel all need
state or channels this port does not carry. A bounded slice does remain.

## 2. Ranked next three candidate slices

### 1. Fold the grenade-bounce gain at construction (recommended)

- Bundle: `c3:7497-7498` `case f.d.Bounce: return [l("grenade-bounce", 0.25 + 0.75 * Math.min(1, n))]`;
  `l` sets `gain` from its second argument (`c3:7422-7438`); the mechanism is mirrored by
  `plays_with` (`src/audio/route.rs:150-152`) and by Splash's fold (`route.rs:170-178`).
- Production: in `src/audio/route.rs:163` remove `Bounce` from the `Bow | BowDraw | ArrowHit |
  Throw | HatOff | Bounce => self.plays(Preset::Arrow)` arm; add
  `Bounce => self.plays_with(Preset::Arrow, 0.25 + 0.75 * size.min(1.0), 1.0),`. Correct the
  false comment at `src/sim/projectile_expire.rs:16-17` in the same slice. `Layer::of_event`
  keeps `Key::Event(Bounce)`, so the limiter key, preset and audibility do not move.
- Live change: a wall bounce at 190 px/s (n = 0.76) starts at gain 0.82 instead of 1.0; a ground
  rebounce at 100 px/s (n = 0.5) at 0.625; n >= 1 stays at 1.0. Only Bounce voices change level.
  No sim state, RNG draw, HP, push, stun, hat, digest or other event changes.
- Tests: add three or four assertions to `src/audio/tests/route.rs` (121 lines, already wired at
  `src/audio/tests.rs`, no `mod.rs` edit). Read `Event::Bounce.route(Who::NONE, n, 0.0, 0.0)
  .voices()[0].gain`; assert n=0.5 -> 0.625, n=0.76 -> 0.82, n=2 -> 1.0 (clamp), n=0 -> 0.25.
  Controls: `ArrowHit`, `HatOff`, `Bow` at n=0.5 keep gain 1.0 and `Preset::Arrow`; Bounce stays
  audible and Arrow. Do not read the jittered mixer gain (`last_voice()`).
- Fail-on-old: **compiles against `3902e63`**. `Event`, `Event::route`, `Who::NONE`, `voices()` and
  the `pub(crate)` `Layer::gain` all exist at HEAD; the test names no new symbol. Only the Bounce
  gain assertions go red (gain 1.0); every control stays green.
- PARITY: row 80's list of folded arms and row 4's §3 "existing preset/gain choice" sentence need
  wording updates; no status, count or bucket moves (81/36/1/6, 23/10/4, Open none).

### 2. Wall ricochet Spark puff and jitter (bounded code, not verifiable here)

- `c3:6410-6420` adds a size-0.7 Spark puff at `atan2(-I,-N) + 0.9 * t.rng.signed()` and spends
  the trail; `src/sim/projectile_step.rs:62-63` emits only `Bounce`. Needs `w.rng.signed()`, a
  `DustKind::Spark` and an effects draw arm. The RNG draw moves the golden digest and the channel
  cannot be visually proven without the capture this brief forbids. Not recommended.

### 3. Dragon/Giant deflect (infrastructure, not a single slice)

- `c3:3500-3505` rolls from the off-centre impact, `c3:3507-3537` reflects, scales velocity and
  damage by 0.7, halves `pen`, sets `passed` and `wild = 1`; call at `c3:6368-6371`.
  `Projectile` (`src/sim/projectile.rs:28-72`) has no `wild`, so 63 literals change, plus a def flag
  and an RNG draw ahead of the direct-hit draw. Not bounded.

Also deferred and larger: the full `alight` field and arrow kindled arm need a `Projectile` field
across the same 63 literals plus archer kindle state; `flinchAt`/duck (`c3:24201-24203`) has no
port render consumer. Row 75 (cursor opacity) is accepted by rule and row 78 is test-only; neither
is a player slice.

## 3. Recommendation

Dispatch **rank 1 alone**. One writer owns `src/audio/route.rs` (one arm),
`src/sim/projectile_expire.rs` (one comment line) and `src/audio/tests/route.rs` (assertions). No
second writer, no worktree, no new state, no RNG, no `Projectile`/`UnitDef` field, no asset, no
`coverage.rs` edit (248 lines, over cap) and no capture. Line-cap estimate: `route.rs` 225 -> 227
(pre-existing overage, unchanged in kind), `projectile_expire.rs` 138, `tests/route.rs` 121 ->
about 145. Proof before any completion claim: a pinned red-then-green log with only `route.rs`
restored byte-identically for red, an unpiped full gate log from the coordinator, and an assertion
that `Ricochet`, `HatOff`, `ArrowHit`, HP, push, stun, hat, sim RNG, the golden digest and the
ring's stored size (0.76 / 0.5) are unchanged.

## 4. Blockers and facts for the coordinator

- Do not change the ring magnitude. The sim tests pin `Bounce` size 0.76 and 0.5; the fold belongs
  only in `route.rs`, where `size` is the reference's `n`.
- Do not fold `HatOff`, `Bow`, `BowDraw`, `ArrowHit` or `Throw` in this slice. Their own bundle
  gains (`c3:7496`, etc.) are separate work and one lane carries one job.
- Do not ask the lane to split `route.rs` for the pre-existing 225-line overage; that is a broad
  rewrite, not this slice.
- Correct the false `projectile_expire.rs:16-17` comment in the same lane; leaving it would record
  a fold that does not exist on old trees and would exist after this one.
- Do not reopen row 75 or 78, add a Spark channel, add `wild` to `Projectile`, or add a real
  `alight` field here. No gate, test, build or capture was run in this audit; no completion claim
  is made.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-16.md`.
Summary: after #172 one bounded slice remains, the `Event::Bounce` gain fold at `c3:7497-7498`
through the existing `plays_with` helper (`route.rs:150-152`); one production arm, one comment and
a route test, with a fail-on-old that compiles against `3902e63`. Factual corrections: the
`projectile_expire.rs` comment and feasibility-15's gain-as-accepted-choice wording are wrong, the
`Projectile` literal count is now 63, and PARITY row 80's "no `Sfx` reaches hat-off" reason is stale.
