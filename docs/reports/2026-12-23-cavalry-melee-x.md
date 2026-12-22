# Cavalry melee `X`: exact damage, shield, push/stun and block spark

2026-12-23 · addendum to `docs/reports/2026-12-23-cavalry-engage-exact.md` ·
branch `fix/cavalry-engage-exact`

## Bundle semantics, verified line by line

`X` (`docs/research/assets/c3e6031.pretty.js:15888-15900`):

- `e = r.B(t, e)` resolves the target (`St`, `:11313-11318`): if it is climbing,
  the blow is redirected to `perch[e] - 1` when that unit is current.
- `c = r.h(t, e, 32, i)` is `T` (`:10990-11027`). It reads the shield arc
  against the attacker's position and returns `m = 1 - block`, applies plague
  and water armour, subtracts `32 * m`, and stamps hit fields and morale.
- `r.p(t, e, n, o, 100 * c, 0.25 * c)` is `et` (`:11236-11243`): it returns
  whole when the victim's `climb > 0`, else `vx += n * (100*c / max(0.25, mass))`
  (same for `vy`) and `stun = max(stun, 0.25*c)`.
- `r.g(t, i, e, c)` is `st` (`:11254-11266`): when `c >= 1` it does nothing;
  otherwise it emits `Block` at the victim at size `1 - c`, then draws
  `rng.next() < 0.5` for the side and `0.6 * rng.next()` for the angle, and adds
  one Spark at `victim + (attacker - victim)/len * radius[victim]`.
- `c >= 1` then emits `Strike`, `attack = 1`, `cooldown = rng.range(0.8, 1.25)`,
  and the 50 percent recoil (`subState = 2`, `timer = time + rng.range(0.8, 1.25)`).

## Production changes

- New `src/sim/cavalry_x.rs` (86 lines) owns `X`: 32 damage through
  `damage::apply`'s returned shield multiplier, the mass-scaled push and stun
  (skipped whole for a climbing victim), the `Block` sound plus Spark on a
  blocked hit, the `Strike` sound when unblocked, and the cooldown/recoil draws.
  It reuses the existing `DustKind::Spark`, `Sfx::Block`, `Sfx::MeleeHit`,
  `motion::motion_for` mass and `voices::who`.
- `src/sim/cavalry.rs` (175 lines) now calls `cavalry_x::melee` from the Charge
  fallback and the wet Engage; the header doc points at the new module.
- `src/sim/mod.rs` registers `mod cavalry_x;`.
- `src/sim/state.rs`: the `CHARGE_HOLD` doc is corrected. It claimed the bundle
  shows `timer = time + 0.95` next to `subState = 2`; the bundle's sub-state 2
  timer is `time + rng.range(0.8, 1.25)` (`:15899`). The constant stays because
  it is live for `entry_timer(CHARGE)` and the ant strike (`melee::strike`); the
  corrected doc says it is not the Cavalry hold. It is not provably dead:
  `entry_timer` can still overwrite a live hold timer on a state flip, which is
  itself a recorded divergence, so no behavior was changed here.

## Genuinely unbounded pieces

- `r.B` perched redirect (`:11313-11318`): in the bundle a climber's perch is a
  Tree **unit** (`u.perch[e] - 1`, checked with `u.isCurrent`/`perchGen`). This
  port stores `stance.perch` as a **terrain** index + 1 (`src/sim/stance_perch.rs`:
  `perch = ti as u32 + 1`), and melee has no terrain damage path. There is no
  unit to redirect to, so the redirect is not ported; the blow lands on the
  climber. Recorded here rather than approximated.
- The Spark's oil ignite roll (`:11251-11252`, `rng.next() < 0.3`): this port
  has no oil field (row 28, accepted divergence), so no draw is made.

## Tests

`src/sim/cavalry_melee_x_tests.rs` (161 lines), driven through `step::step` so
it runs against both trees:

- `x_deals_32_damage_not_the_brush_55`
- `x_pushes_along_the_blow_and_stuns_by_mass`
- `a_shield_block_scales_the_blow_and_draws_the_spark_in_order` (exact spark
  angle, size, position, cooldown and RNG stream)
- `a_climbing_victim_takes_the_blow_but_no_push_or_stun` (control)
- `a_shield_facing_away_blocks_nothing_and_raises_no_spark` (control)
- `a_target_outside_the_padded_reach_is_not_hit` (control)

Raw targeted suites on the final tree: `cavalry` 39 passed, `trample` 19,
`attack` 45, `state` 46, `step_move` 9, `determinism` 2, golden 1.
`cargo fmt --check` clean; `cargo clippy --all-targets` no warnings.

## Fail-on-old (sequential, final bytes)

Old tree was `git show HEAD:` for `mod.rs`, `cavalry.rs` and `step_move.rs`; the
two test modules were registered in the old `cavalry.rs` for the run only.
Restored files hash to:

```
239a54413de6262052e3fafec31bda1021a76b9723795b1f3961d3d81d4dc1fc  src/sim/mod.rs
d36c99e0dda98102d7eb6c9814bdca7b88549d26178f674359e1952e4733bb76  src/sim/cavalry.rs
8b95650ad7a35e8e11e6b6c0e52e1d06016263b93e92270d58f29db04f8f2523  src/sim/step_move.rs
ed7bacac94b29238f7414bac3cfdfc7b50baa5f562eb55fad91aac8b7e74b37c  src/sim/cavalry_x.rs
adf8a8f20d8c6d46726c9adc1cc857f09f727157703ca974532a21136fda6ecb  src/sim/cavalry_engage_exact_tests.rs
691790e75df7a863f13ed654414f536727b9b6daa486af2782a9295bf38eb063  src/sim/cavalry_melee_x_tests.rs
```

1. `X dealt 55, not 32` (tests:54)
2. `push 0 not 333.3333` (tests:66)
3. `blocked X dealt 19.25, not 11.200001` (tests:107)

## Golden

Unchanged: `golden trajectory digest 148fa57c4e25376f · 40 units · 1200 ticks ·
done=false · winner=None · macos aarch64`. The drawing has no Cavalry, so no
new draw enters it; no assertion was relaxed and nothing was re-recorded.

## Line counts

```
175 src/sim/cavalry.rs
 86 src/sim/cavalry_x.rs
161 src/sim/cavalry_melee_x_tests.rs
509 src/sim/step_move.rs
```

## Changed files

- `src/sim/cavalry_x.rs` (new)
- `src/sim/cavalry.rs`
- `src/sim/mod.rs`
- `src/sim/state.rs` (doc only)
- `src/sim/cavalry_melee_x_tests.rs` (new)
- `PARITY.md` (section 9 paragraph)
- `docs/reports/2026-12-23-cavalry-melee-x.md` (this report)

`src/sim/step_move.rs` was not changed in this addendum. The full gate was not
run; it is left to the coordinator.

## Factual note on prior data

`docs/research/data/unit-stats.json` lists the Roman shield as
`{"arc":0.5,"block":0.5}`, but the bundle's Roman def is
`shield: { arc: 0.5, block: 0.65, brace: 40 }` (`c3:5549`), and the production
table also carries 0.65 (`assets/data/unit-stats.json`). The extracted JSON's
0.5 is stale; the port was already correct.
