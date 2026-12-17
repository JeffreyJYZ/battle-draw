# 2026-12-17: fourteenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-14.md`. One tree, no worktree.
HEAD `f25ebd9` (PR #170, swept bullet hat knock), branch `main`; `git status --short` showed only
the untracked brief. `c3` = `docs/research/assets/c3e6031.pretty.js`. No source, test, data,
PARITY, asset, brief or existing report was touched; no gate, test suite, build, capture, commit
or push was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out: `git log --oneline -12` ends at `f25ebd9` (#170), then `76b768f`
   (#169 direct-hit morale shock) and `5f94f24` (#168). Brief line 7's PR list is accurate.
   Brief line 28 checks out: `PARITY.md:11-22` gives 124 rows, 81 match / 36 differs / 1 missing /
   6 invented; the 37 differs-or-missing rows are 23 accepted divergence + 10 accepted by rule +
   4 deliberate additions, Open none. No count or bucket may move.
2. Feasibility-13's rank 1 and rank 2 both landed (#169, #170), so "dispatch rank 1 alone" is
   superseded. Its rank 3 is the only live lead from brief line 11; deflect stays infrastructure.
3. Brief line 11 is accurate. `rg -n 'suppression|flinch|duck' src` finds no match. `B.x`
   (`c3:11228-11235`) subtracts `morale.suppression` and stamps `flinchAt`; that stamp has one
   read, the duck render gate at `c3:24201-24203`, with no port consumer. The sim half is bounded;
   the duck half is a separate render channel.
4. **Error in feasibility-13 line 42:** it places the near-miss detector in `projectile_hit.rs`,
   whose `first_hit` takes `&World` (`src/sim/projectile_hit.rs:28`). `B.x` mutates morale, so the
   pass must be a separate `&mut World` step, not an edit to `first_hit` alone.
5. **Correction to feasibility-13 lines 40/42:** adding a `suppression` field to `Morale` is not
   needed. `rg -n suppression` in the bundle finds 12 `c3` declarations, all 0 except Cavalry
   `0.01` (`:15595`) and Ape `0.02` (`:17291`), plus `module466.txt:75` at 0. One name-keyed helper
   beside `for_unit` (`src/sim/morale_table.rs:105-154`) covers every shipped def, so no struct
   field, constructor signature or `morale_table_nonbreak.rs` row needs to change.
6. **Correction on the bundle's "before the wall" gate:** `z = t.walls.raycast(...)` (`c3:6303`,
   `W = z` at `:6305`) has no port counterpart; `step_one` tests only `wall_at(w, to)`
   (`src/sim/projectile_step.rs:57`). Under the port's existing endpoint-only wall model the
   faithful bound is `t <= 1`. Do not add a wall raycast in this slice.
7. **New finding, absent from feasibility-13's deferred list:** `onPunctured` is inert for every
   shipped brush. The only unit callbacks are Slime (`c3:23528`), which returns `false` so the
   `c3:6373-6378` branch never fires, and Barrel (`c3:18235`), which is a terrain here; Ant and
   the shared def declare `void 0` (`module527.txt:453`, `c3:15086`). It is not a missing slice.
8. `src/sim/damage.rs:17 HIT_POW_SCALE` is a second dead constant after `STOP_THRESHOLD` (`:19`):
   `rg -n HIT_POW_SCALE src` finds only its definition. Both feed render springs only
   (`c3:11014`, `:26180`, `:11017`, `:25995-25996`), so neither is a bounded sim slice.

## 1. Assessment

Near-miss morale suppression is the only bounded, code-reachable mismatch left: no new state,
art, RNG or capture, with a fail-on-old test against `f25ebd9`. The other live arms need a new
effect channel plus a capture (wall ricochet Spark) or ripple `wild` across 57 literals (deflect).
No accepted-divergence row closes without a missing render channel. A bounded slice does remain.

## 2. Ranked next three candidate slices

### 1. Near-miss morale suppression, sim half (recommended)

- Bundle: `c3:6335-6338` `else if (y < z) { const n = M + 10; A < n*n && Object(B.x)(t,e) }`.
  `M = c[e] + D` at `:6333` with `D = 4` for plasma (`:6302`); `A` is the squared closest
  distance at `:6330-6332`; `y = W` is the chosen hit fraction and a direct hit requires
  `A < M*M` (`:6334`). The `else if` therefore fires for every non-hit body inside `radius + 10`
  whose closest approach precedes the wall, including bodies behind the one directly hit.
  `B.x` is export `x` (`c3:10910-10912`), defined at `c3:11228-11235`. Nonzero values: Cavalry
  `0.01` (`:15595`), Ape `0.02` (`:17291`); the other ten `c3` declarations are 0 (`:1491`,
  `:2149`, `:5233`, `:5571`, `:12398`, `:15268`, `:20827`, `:21400`, `:22519`, `:23167`) and so
  is `module466.txt:75`.
- Production: add `pub fn suppression(name: &str) -> f32` beside `for_unit`
  (`src/sim/morale_table.rs:105-154`) returning `0.01` / `0.02` / `0.0`. Add a new
  `src/sim/bullet_near_miss.rs` with `suppress(w: &mut World, p: &Projectile, from: Vec2,
  to: Vec2)` that reuses the segment projection and skip predicates of `first_hit`
  (`src/sim/projectile_hit.rs:28-54`: dead, same team, airborne, `passed`, `submerged`, frozen
  aquatic) and applies `A < (radius + extra + 10)^2` with `extra = 4` for plasma and `t <= 1`.
  Call it from `src/sim/projectile_step.rs:99-103`, gated on `!p.lobbed()`, before the direct-hit
  arm at `:126-169`. Wire the test with two `#[cfg(test)] #[path]` lines in `src/sim/mod.rs`
  (currently 182 lines, so 184 after).
- Live change: an Ape loses `0.02` and a Cavalry `0.01` morale when a bullet or plasma bolt
  passes within `radius + 10` (plasma `radius + 14`) but outside the hit radius before the wall;
  every other brush loses 0. The landed direct-hit shock (`src/sim/damage.rs:123`, #169) stays
  separate, so a body that is both hit and near another shot is not double-charged. HP, push,
  stun, hat knock, sound and RNG draw order are unchanged. Morale can cross break/rally sooner,
  so ordinary volleys can change the seeded battle.
- Tests: new `src/sim/bullet_near_miss_tests.rs` driving production `projectile_hits` with a
  built `World`, `mk_unit`, `index_of` and a `Projectile` like `bullet_hat_knock_tests.rs:42-77`.
  Cases: Ape near-miss `0.02`; Cavalry `0.01`; Soldier and Piranha zero; direct-hit Ape loses
  exactly the `0.03` shock and no extra `0.02`; far miss (`> radius + 10`) zero; exact boundary
  (`A == (radius + 10)^2`) zero; a second qualifying body behind the directly hit body still
  suppressed; plasma band `radius + 4 .. radius + 14`. The oracle must use transcribed
  constants, never `suppression()`.
- Fail-on-old: **compiles against `f25ebd9`**. The test reads only `projectile_hits`, `World`,
  `mk_unit`, `index_of`, `Projectile` and `Unit::morale`, all present at HEAD. Red only on the Ape
  and Cavalry near-miss cases; controls stay green, including the direct-hit Ape, which already
  loses `0.03` at HEAD through #169.

### 2. Wall ricochet Spark puff and jitter (bounded but not verifiable under this brief)

- Bundle: `c3:6410-6420`: on `z <= 1`, emit `Ricochet` at the wall crossing `w + N*z` at 0.6,
  add a size-`0.7` Spark puff at `atan2(-I,-N) + 0.9 * t.rng.signed()`, and spend the trail
  `it(t,e,w,L,N,I,z)`. Port `src/sim/projectile_step.rs:55-79` emits `Ricochet` at `to` at 0.6
  and raises no puff and no RNG draw.
- Production: needs one `w.rng.signed()` draw, a `DustKind::Spark` variant in
  `src/sim/dust.rs:18-29` (the channel is `World::dust`, `src/sim/world.rs:48`) and an effects
  draw arm; Spark is named only in comments at `src/battle/effects/kinds.rs:5` and
  `src/battle/effects/tests.rs:59`. Because the port has no raycast `z`, the impact point would
  be `to`, an accepted approximation rather than the bundle's crossing.
- Live change: a wall ricochet gains a Spark and perturbs the RNG, so the golden digest moves.
  Tests: assert the Ricochet sound and one dust request with Spark kind and size 0.7. Fail-on-old
  compiles against `f25ebd9` if the test names no new variant; red on the new request only. Not
  recommended: the new channel cannot be visually proven without the capture this brief forbids.

### 3. Dragon/Giant deflect (infrastructure, not a single slice)

`c3:3500-3505` rolls from the off-centre impact, `c3:3507-3537` reflects, scales velocity and
damage by 0.7, halves `pen`, sets `passed` and `wild = 1`; call at `:6368-6371`. `Projectile`
(`src/sim/projectile.rs:28-72`) has no `wild` field, so 57 explicit literals change, plus a def
flag and an RNG draw preceding the direct-hit draw. Not bounded; unchanged from feasibility-13.

## 3. Recommendation

Dispatch **rank 1 alone**. One writer owns a new `src/sim/bullet_near_miss.rs`, two lines in
`src/sim/projectile_step.rs:99-103`, two test-wiring lines in `src/sim/mod.rs`, the new
`src/sim/bullet_near_miss_tests.rs`, and one helper appended to `src/sim/morale_table.rs`.
No second writer, no worktree, no new state, no `Projectile` or `UnitDef` field, no data or asset
change, no RNG spend. Line-cap estimate: helper + new module about 60 lines, `projectile_step.rs`
189 -> about 192, `mod.rs` 182 -> 184, tests about 110 lines; all under 200. Proof before any
completion claim: a pinned red-then-green log with `projectile_step.rs` and the helper restored
byte-identically for red, the full gate log unpiped by the coordinator, and a determinism re-run
with `GOLDEN` re-recorded only if red (`src/sim/determinism_tests.rs:74`). Assert HP, push,
stun, hat, sound and RNG are unchanged. PARITY row 4 wording narrows; it closes no row and moves
no count or bucket (81/36/1/6, 23/10/4, Open none). No capture: morale is sim-visible.

## 4. Blockers and facts for the coordinator

- Rank 1 is a correctness fix, not a data edit: the bundle stores these values in the morale
  table (`c3:15595`, `:17291`), not in `unit-stats.json`. Do not add a `suppression` key there.
- Do not implement the near-miss in `first_hit`: it borrows `&World`. Use a separate mutating
  pass and apply the same skip predicates, or a submerged/frozen body will be suppressed when
  the bundle skips it.
- Do not gate on "before the closest direct hit". The bundle's `else if (y < z)` is per body
  against the wall fraction, so a body behind a directly hit body can still be suppressed.
- Omit `flinchAt` and the duck channel; they have no port consumer (`c3:24201-24203`). Adding
  them makes this a render slice with a required capture.
- Rank 2 needs a new `DustKind::Spark` and an RNG draw; rank 3 needs `wild` on 57 literals.
  Neither belongs in the rank-1 brief.
- Drop `onPunctured` from the deferred list (finding 7): every shipped brush is inert there.
- Still deferred: `stopAt`/`hitPow` springs, wall raycast, perch redirect, stuck-arrow decal, oil,
  blind guard and marker, flock filters, pose channels, live meat ramp, barrel burn/hp, blast
  peels and flying hats, row 75, row 78. No gate, test, build or capture was run here; no
  completion claim is made.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-14.md`.
Summary: after #170, exactly one bounded slice remains, near-miss morale suppression (`c3:6335-6338`,
`B.x` at `:11228-11235`): one name-keyed helper plus a mutating pass, a fail-on-old test that
compiles against `f25ebd9`, no new state and no RNG. Wall ricochet Spark needs a new effect channel
and a capture; deflect is infrastructure. Factual corrections: the near-miss pass cannot live in
`first_hit`, no `Morale` field is needed, the wall bound is `t <= 1`, and `onPunctured` is inert.
