# 2026-12-17: fifteenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-15.md`. One tree, no worktree.
HEAD `f0d44a2` (PR #171, near-miss morale suppression), branch `main`; `git status --short` showed
only the untracked brief. `c3` = `docs/research/assets/c3e6031.pretty.js`. No source, test, data,
PARITY, asset, brief or existing report was touched; no gate, test suite, build, capture, commit
or push was run.

## 0. Factual checks and errors found

1. Brief lines 3 and 28 check out. `git log --oneline -12` ends at `f0d44a2` (#171), then
   `f25ebd9` (#170), `76b768f` (#169), `5f94f24` (#168), `91e0f36` (#167), `e19ae14` (#166),
   `30a5487` (#165), `163af6e` (#164), `274c12d` (#163); line 7's nine named PRs are accurate.
   `PARITY.md:11-22` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented; the 37
   differs-or-missing rows are 23 accepted divergence / 10 accepted by rule / 4 deliberate
   additions, Open none. No count or bucket may move.
2. **Stale recommendation carried from feasibility-14 into brief line 11:** feasibility-14's rank 1
   (near-miss morale suppression) landed as #171. Its "dispatch rank 1 alone" line is superseded.
   Line 7 already lists #171 as landed, so the brief is internally consistent, but a reader of
   line 11 alone would re-dispatch landed work. Flag this before any implementation dispatch.
3. **Stale count in feasibility-14 and brief line 11:** "57 `Projectile` literals" is now 61
   (`rg -o 'Projectile \{' src | wc -l`), 11 in production files and 50 in test files, after the
   #170 and #171 fixtures. Deflect still needs a field on every literal; the number is wrong.
4. `rg -n -i 'duck|flinch' src` finds only a test name at `bullet_near_miss_tests.rs:150`; there is
   no render consumer. `flinchAt` (`c3:24201-24203`) remains a render channel, not a bounded sim
   slice. `onPunctured` remains inert for every shipped brush (feasibility-14 §0 item 7).
5. **New correctness finding, absent from PARITY and every prior report:** the grenade's two
   bounce arms queue no `Bounce` sound. `c3:3715-3720` emits `X.d.Bounce` on a wall bounce at
   `0.8 * min(1, speed/200)` at the pre-move position; `c3:3781-3786` emits it on a ground
   re-bounce at `min(1, speed/200)` at the current position, before the velocity scatter. The
   bank voice exists (`c3:7497-7498`, `l("grenade-bounce", 0.25 + 0.75*min(1,n))`) and
   `Event::Bounce` is routed (`src/audio/route.rs:163`), yet no `Sfx` variant maps to it
   (`src/audio/catalog.rs:91-125`) and neither `src/sim/projectile_step.rs:57-66` nor
   `src/sim/projectile_expire.rs:35-53` emits one. Details in rank 1.
6. Brief line 12's wall-ricochet lead checks out: the Spark puff (`c3:6410-6420`) needs a new
   `DustKind` and an effects draw arm, so it cannot be visually proven under this brief.
7. `src/sim/mod.rs` is 186 lines, not the 184 feasibility-14 projected. Two new test-wiring lines
   take it to 188, still under the 200-line cap.

## 1. Assessment

One bounded, code-reachable mismatch remains: the missing grenade `Bounce` sound. It needs no new
state, art, pool, RNG draw or capture, and the target event is already routed. Wall ricochet Spark
needs a new effect channel plus a capture; Dragon/Giant deflect needs a `wild` field across 61
literals and a def flag. Both are larger phases. A bounded slice does remain.

## 2. Ranked next three candidate slices

### 1. Grenade wall and ground bounces must queue `Bounce` (recommended)

- Bundle: wall `c3:3715-3720`; ground `c3:3781-3786`; bank voice `c3:7497-7498`. The two
  magnitudes are `0.8 * min(1, hypot(vx,vy)/200)` and `min(1, hypot(vx,vy)/200)`; the wall event
  is positioned at `p.x[e], p.y[e]` before the candidate move, the ground one at `p.x[e]` before
  the scatter assignment at `c3:3794-3795`.
- Production: add `Sfx::Bounce` in `src/audio/sfx.rs` (79 lines) and one `Sfx::Bounce =>
  Event::Bounce` arm at `src/audio/catalog.rs:91-125`. Emit in `src/sim/projectile_step.rs:57-66`
  inside the `p.lobbed()` wall branch, at `from.x` with `0.8 * (speed/200.0).min(1.0)` computed
  before `vel *= WALL_RESTITUTION`. Emit in `src/sim/projectile_expire.rs:35-53` at `p.pos.x`
  with `(speed/200.0).min(1.0)` computed before `p.vel` is scattered. Add the variant to the two
  arrays in `src/audio/tests/coverage.rs:127-149` and `:188-219` so coverage stays exhaustive.
- Live change: a lobbed grenade bouncing off a solid or the ground becomes audible; the bullet
  wall branch keeps `Ricochet` (`c3:6411`), the plasma wall branch keeps its burst, and HP, push,
  stun, hat, motion, RNG draw order and the golden digest are unchanged (the ring records a sound
  but does not consume the sim RNG).
- Tests: new `src/sim/grenade_bounce_sound_tests.rs`, wired with two `#[cfg(test)] #[path]` lines in
  `src/sim/mod.rs`. Reuse the 190 px/s wall fixture at `src/sim/projectile_step_tests.rs:40-59`
  and assert one `Bounce` at size `0.76`; add a life-expiry fixture with `bounces = 1` and assert
  one `Bounce` at the pre-scatter speed. Controls: a grenade that bursts on the wall emits no
  `Bounce` when plasma, a bullet at the wall keeps `Ricochet` and emits no `Bounce`, and a grenade
  with `bounces = 0` that bursts emits no `Bounce`. The oracle reads `sounds.kind_name` /
  `sounds.size`, never `Sfx::Bounce`.
- Fail-on-old: **compiles against `f0d44a2`**. The test reads only `Projectile`, `World`,
  `mk_terrain`, `projectile_hits`, `sounds.written`, `kind_name` and `size`, all present at HEAD;
  it names no new symbol. Red only on the two `Bounce` assertions; all controls stay green.

### 2. Wall ricochet Spark puff and jitter (bounded code, not verifiable here)

- Bundle: `c3:6410-6420` emits `Ricochet` at 0.6, adds a size-0.7 Spark puff at
  `atan2(-I,-N) + 0.9*t.rng.signed()` and spends the trail; `src/sim/projectile_step.rs:67-77`
  emits only `Ricochet`. Needs one `w.rng.signed()` draw, a `DustKind::Spark` variant and an
  effects draw arm. The impact point stays `to` because the port has no wall raycast `z`.
- Live change: a wall ricochet gains a Spark and moves the golden digest. A fail-on-old test can
  assert the Ricochet and one dust request without naming the new variant, but the new channel
  cannot be visually proven without the capture this brief forbids. Not recommended.

### 3. Dragon/Giant deflect (infrastructure, not a single slice)

- `c3:3500-3505` rolls from the off-centre impact, `c3:3507-3537` reflects, scales velocity and
  damage by 0.7, halves `pen`, sets `passed` and `wild = 1`; call at `c3:6368-6371`. `Projectile`
  (`src/sim/projectile.rs:28-72`) has no `wild`, so 61 literals change, plus a def flag and an RNG
  draw that must precede the direct-hit draw. Not bounded.

## 3. Recommendation

Dispatch **rank 1 alone**. One writer owns `src/audio/sfx.rs`, `src/audio/catalog.rs`,
`src/sim/projectile_step.rs`, `src/sim/projectile_expire.rs`, `src/audio/tests/coverage.rs`, the
new `src/sim/grenade_bounce_sound_tests.rs`, and two lines in `src/sim/mod.rs`. No second writer,
no worktree, no new state, no `Projectile` or `UnitDef` field, no RNG spend, no capture.
Line-cap estimate: `sfx.rs` 79 -> 80, `catalog.rs` 127 -> 128, `projectile_step.rs` 195 -> about
198, `projectile_expire.rs` 119 -> about 123, `mod.rs` 186 -> 188, tests about 90 lines; all under
200. Proof before any completion claim: a pinned red-then-green log with both sim files restored
byte-identically for red, the full gate log unpiped by the coordinator, a determinism re-run
(no digest change expected), and assertions that `Ricochet`, HP, push, stun, hat, sound draw count
and the golden digest are unchanged. PARITY row 4 wording may narrow; it closes no row and moves
no count or bucket (81/36/1/6, 23/10/4, Open none).

## 4. Blockers and facts for the coordinator

- Do not emit `Bounce` in the bullet wall branch (`src/sim/projectile_step.rs:67-77`): the bundle
  names `Ricochet` there (`c3:6411`), while `Bounce` is grenade-only (`c3:3716`, `:3782`).
- Do not size the ground bounce from post-scatter velocity. `c3:3785` reads `vx/vy` before
  `c3:3794-3795` overwrites them.
- Do not fold a Spark `DustKind`, capture or deflect `wild` field into rank 1; each is its own
  phase and two of them need channels this brief forbids.
- Do not re-dispatch feasibility-14's rank 1 (#171) or quote its stale 57-literal count.
- Still deferred: `flinchAt`/duck, `onPunctured`, wall raycast and jitter puff, Spark, deflect,
  `stopAt`/`hitPow` springs, perch redirect, stuck-arrow decal, oil, blind guard and marker,
  flock filters, pose channels, live meat ramp, barrel burn/hp, blast peels and flying hats,
  row 75, row 78. No gate, test, build or capture was run here; no completion claim is made.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-15.md`.
Summary: after #171 one bounded slice remains, the missing grenade `Bounce` sound at
`c3:3715-3720` and `c3:3781-3786`, bridged by one `Sfx` variant to the already-routed
`Event::Bounce`. Rank 2 needs a Spark channel and a capture; rank 3 needs `wild` on 61 literals.
Factual corrections: feasibility-14's rank 1 landed as #171, its 57-literal count is now 61, and
`src/sim/mod.rs` is 186 lines. A bounded slice does remain.
