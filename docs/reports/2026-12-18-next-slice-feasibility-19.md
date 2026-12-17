# 2026-12-18: nineteenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-19.md`. One tree, no worktree.
At reading: HEAD `10ba8d8` on `fix/arrow-hit-gain`, `origin/main` `fde8993`, so the brief's
line-3 tree/CI claim is current. `c3` = `docs/research/assets/c3e6031.pretty.js`. `git status`
showed `M docs/reports/2026-12-14-hud-pass.md`, `?? crops/`, `?? docs/briefs/2026-12-18-…md`;
all left untouched. No source, test, data, PARITY, asset, brief or existing report was edited;
no gate, test suite, build, capture, commit or push was run.

## 0. Factual checks and errors found

1. Brief lines 7 and 26 check out. `PARITY.md:11-18`: 124 rows, 81 match / 36 differs / 1
   missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence / 10
   accepted by rule / 4 deliberate additions, Open none. No count or bucket may move.
   `rg -o 'Projectile \{' src | wc -l` gives 63, matching brief line 11 and report 18;
   feasibility-13's 57-literal count stays stale.
2. Feasibility-18's three recommendations all landed ahead of merged `fde8993`: rank 1 as
   `005ed91` (ArrowHit gain), rank 2 as `de7825e` (small-Splash brush silence), rank 3 as
   `10ba8d8` (Ui rate jitter, HEAD). Its "dispatch rank 1 alone" line is fully superseded.
   Its §2 rank-2 incomplete brush list was corrected by the splash lane, and its stale
   `route.rs:216` citation by the Ui lane. No prior-report factual error is still live.
3. **False production comment.** `src/audio/route/arms_combat.rs:11-13` calls the bundle's
   `n`-gated Strike layers "size-gated". The IIFE `(b,t,e,n,o)` is called `(b,y,n,o,l)`
   (`c3:7560-7561`, `:7619`): `e` is the 3rd `L` argument (size, `s.size[e]` at `:8159`),
   `n` is the 4th, `Math.random()` (`:8160`). Gains use `e` (`c3:7607`, `:7613`); the
   conditional animal calls use `n` (`:7562`, `:7579`, `:7584`, `:7590`, `:7594`, `:7601`).
   The port gates six of them on `size`. Fix in rank 1.
4. Verified dead leads, so no proposal below revives them: all Ricochet emitters pass
   `Who::NONE` (`projectile_step.rs:72-78`, `:157`, `projectile_flame.rs:143-145`), so the
   bundle's `e >= 0` gain branch (`c3:7460-7462`) is unreachable; `Lightning`/`ChestBeat`
   have no sim emitter; the per-unit ice-crack gate (`c3:6523`) has no port pass. Report 18
   §0 item 5 also holds: `projectile_step.rs:47-50` sends Archer shots to `arrow_path::step`,
   so the shared step's ArrowHit arm is test-only.

## 1. Assessment

A bounded correctness slice does remain, but it is not another direct-arm gain fold: the
Bounce, BulletHit, Ricochet, Steam, HatOff, ArrowHit, small-Splash and Ui folds are all landed
(`route.rs:164-171`, `:179-190`, `:193-195`, `:220`). The one fresh mismatch is the `Strike`
arm: six conditional animal-call layers are gated on event magnitude instead of the event's
random draw. Both inputs already exist at `Event::route` (`route.rs:158`) and in ring events
(`events.rs:32-35`), so no state, asset, RNG draw, effect channel or capture is needed.
WaterShock's count deviation (`shock.rs:15-22`) is bounded to change but is a documented
accepted choice, not a plain correctness fix. The named larger leads (Spark, deflect, full
`alight`, duck render, rows 75/78) stay infrastructure or accepted.

## 2. Ranked next three candidate slices

### 1. Gate Strike's animal calls on the event random draw (recommended)

- Bundle: `c3:7560-7619`. Zombie extra `t && n < 0.2` (`:7562`); Giant `n < 0.15` (`:7579`);
  Ape `n < 0.3` (`:7584`); Boar `n < 0.45` (`:7590`); Rat `n < 0.5` (`:7594`); Alligator
  `n < 0.25` (`:7601`), all with `n` = event random. Snake/Slime gains keep `e` = size
  (`:7607`, `:7613`). No `...r` on Cheetah, Giant, Snake, Slime, Dragon or Frog.
- Production: `route.rs:235` `Strike => arms_combat::strike(who, size)` passes `random` too;
  `arms_combat.rs:14` takes `random: f32`; gates at `:16`, `:34`, `:41`, `:48`, `:55`, `:65`
  read `random`; the false comment at `:11-13` is corrected. Gains at `:74-91` and every
  `Voice`, `Key`, preset, gain, rate and delay value stay byte-identical.
- Live change: melee strikes add gorilla/boar/rat/gator/giant/zombie-call layers on draws
  below the bundle thresholds (0.30 / 0.45 / 0.50 / 0.25 / 0.15 / 0.20) instead of almost
  never (emit size is 1.0 at `attack.rs:124` and 2.0 at `giant_swing.rs:36`). No sim state,
  RNG, digest, emitter size, limiter key or preset moves.
- Tests: new `src/audio/tests/strike_random_gate.rs` wired at `tests.rs:194`, pinning each
  six gates just under/over threshold at size 1.0 and 2.0, with controls that Snake/Slime
  gains still use size and Roman/Knight/Ninja/Cheetah/Piranha arms are unchanged. Correct
  the three assertions that encode size-gating: `tests/route.rs:21-29` (Ape, use random 0.0
  vs 0.5 instead of size 1.0 vs 0.2), `tests/risen_voice.rs:90` (Boar random 0.5 -> 0.0,
  size 1.0), and keep `tests/route.rs:40-54` / `tests/params.rs:18` two-layer results by
  leaving their random at 0.0.
- Fail-on-old: **compiles against `10ba8d8`**. No new symbol is named by the tests; `Event`,
  `Event::route`, `Who`, `Voice` and `Layer::gain` exist. Only the new gate cases and the two
  corrected assertions go red; every control stays green.
- PARITY: row 80 (`PARITY.md:187`) wording only. No status, count or bucket moves.

### 2. Derive WaterShock's layer count from magnitude (`c3:7468`)

- Bundle `t = min(8, 3 + floor(n/8))` with `n = s.size[e]` (`:8159`); this port's emitter is
  6..40 (`explosion.rs:75-79`), so the count spans 3..8. `shock.rs:45-49` instead derives 3..=8
  from the ring draw; `route.rs:172` passes `random`, not `size`.
- Bounded code: `water_shock(size, random)` with count `(3 + (size / 8.0) as usize).clamp(3, 8)`
  and the Park–Miller seed still from `random`. Tests to rewrite: `tests/shock.rs:19-47`,
  `:53-70`, `tests/shock_emit.rs:78-83`, `route/layer.rs:193`, `tests/params.rs:136`.
- Caveat: `shock.rs:15-22` records this as a deliberate deviation with a stated rationale.
  The coordinator must approve overriding an accepted choice before dispatch; it is not a
  plain correctness fix and shares `route.rs` with rank 1.

### 3. No third bounded correctness slice; cheapest larger single-lane phase

- No third code-reachable bounded mismatch was found. Ricochet's `e >= 0` branch, Lightning's
  thunder delay (`c3:7551`), ChestBeat's second layer (`:7671-7674`) and the ice-crack grip
  gate (`:6523`) all lack reachable emitters or a port consumer; do not propose them.
- Cheapest larger phase, if ranks 1-2 are declined: the row-58 hat-chance follow-on, giving
  plasma its bundle 0.2 at `projectile_expire.rs:105-109` and keeping Barrel/Mine through
  `explosion::explode` (`explosion.rs` roll). It is single-lane but changes an RNG draw and
  the golden digest, so it needs its own brief and a re-pinned digest.

## 3. Recommendation

Dispatch **rank 1 alone**, one lane. One writer owns `route.rs:235`, `arms_combat.rs:11-16,34,41,48,55,65`,
a new `tests/strike_random_gate.rs`, and three small edits in `tests/route.rs`,
`tests/risen_voice.rs` and `tests.rs`. No second writer, no worktree, no emitter change, no
new `Sfx`/`Voice`/`DustKind`, no capture. Line-cap estimate: `arms_combat.rs` 129 -> 129
(token swaps only), `route.rs` 240 unchanged, `tests.rs` 193 -> 195 (module wiring), new test
about 70 lines, existing test lengths unchanged. Proof before any completion claim: a pinned
red-then-green log with only `route.rs` and `arms_combat.rs` restored byte-identically for red,
an unpiped full gate log from the coordinator, and assertions that every preset, `Key`, gain,
rate and delay value, all emitter sizes, sim RNG and the golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- One lane, one job. Rank 2 also edits `route.rs`; queue it after rank 1 lands.
- Do not change emitter magnitudes (`attack.rs:124` 1.0, `giant_swing.rs:36` 2.0). The fold is
  the gate variable only; the bundle passes size 0.8/1 at `:23231`/`:23417` and gains already
  use size correctly.
- Do not reinterpret `n` as size elsewhere. `Trample` (`arms_combat.rs:108-128`), `Death`
  (`death.rs:13-80`), `Hurt` (`arms.rs:56-74`) and `Ignite` (`arms.rs:108-124`) already use
  `random` for their draw gates and `size` for gains, matching the bundle.
- Shared tree has unrelated `M docs/reports/2026-12-14-hud-pass.md` and `?? crops/`; never
  revert them. Confirm HEAD, branch and `git status --short` at dispatch.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-19.md`.
Summary: one bounded, code-reachable slice remains. The `Strike` arm gates six animal-call
layers on magnitude where the bundle uses the event's random draw (`c3:7560-7619`); fix at
`route.rs:235` and `arms_combat.rs:14-65` with a fail-on-old test that compiles against
`10ba8d8`. WaterShock's count-from-magnitude change is bounded but overrides a documented
accepted deviation. Feasibility-18's three ranks all landed; all other named leads stay
infrastructure or unreachable. Factual correction: the "size-gated" comment at
`arms_combat.rs:11-13` misreads the bundle's `n`.
