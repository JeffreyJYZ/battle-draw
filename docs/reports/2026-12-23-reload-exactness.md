# Reload exactness: brain gate, Grenadier target re-entry cancel, per-gun empty shot

Branch `fix/reload-exactness` cut from `d47086a`, one tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`; every cited line was read directly in this session. No commits, pushes, background shells, GUI probes or full gate were run.

## Bundle evidence

### 1. Reload tick timing

The reload tick is the first statement of each gun brain, after the outer reaction-pause gate:

- Shared ranged brain `L` (`:12873-12943`): `u.reload[i] > 0 && (u.reload[i] -= dt, u.reload[i] <= 0 && (u.reload[i] = 0, u.ammo[i] = n.magazine))` at `:12876-12878`, before the stun return at `:12882`, the Flee branch at `:12886`, and the target branch at `:12888`.
- Grenadier brain (`:4944-5091`): same tick at `:4946-4948`.
- Flamethrower brain (`:4812-4878`): same tick at `:4814-4816`.
- The brain system loop (`:6146-6188`) decrements `stun` and `cooldown` (`:6164-6165`), runs the holding and leaping gates (`:6169-6176`), then the reaction gate `if (u.react[i] > 0) { u.react[i] -= dt; continue; }` (`:6178-6181`), and only then calls `o.brain(t, i, dt)` (`:6184`).

Production ran `attack::tick_reload` at the top of `step::step`, before the reaction gate at `step.rs:218`. The exact defect is that a unit in the reaction pause counted its reload down.

### 2. Grenadier target re-entry cancel

Inside the Grenadier target branch, immediately after `if (e >= 0) {` and before the distance/LOS tests: `u.reload[i] > 0 && u.ammo[i] > 0 && (u.reload[i] = 0);` (`:4960`). It is Grenadier-only: the shared ranged brain `L` has no such line anywhere in `:12873-12943`. An empty magazine (`ammo === 0`) is not cancelled, and the Flee branch (`:4957-4958`) returns before it.

### 3. Per-gun empty-shot reload

- Flamethrower: `if (u.cooldown[i] > 0 || u.reload[i] > 0) return; if (0 === u.ammo[i]) return void (u.reload[i] = 2.2);` (`:4846-4847`) — fixed literal, no RNG draw.
- Grenadier: `if (0 === u.ammo[i]) return void (u.reload[i] = 4 * t.rng.range(0.9, 1.15));` (`:5030-5032`) — one draw.
- Shared ranged `N`: `if (0 === u.ammo[i]) return void (u.reload[i] = c.reloadTime * t.rng.range(0.9, 1.15));` (`:12946-12948`) — one draw; Soldier `reloadTime` 2.4 (`:12342`), Sniper 3.6 (`:20460`).

Production `attack_fire::fire` applied `p.reload() * rng.range(0.9, 1.15)` to every gun, so the Flamethrower jittered and consumed a draw the bundle does not.

## Factual notes and corrections

1. A literal move of the reload tick to the production brain phase would be **less** exact than gating the existing tick. In the bundle the reload tick runs inside the brain *before* the brain's own stun return (`:12876-12882`), while production returns for stun earlier (`step.rs:79-85`). Moving the tick past that return would stop a stunned gun reloading, which the bundle does not do. The tick is therefore gated on `react <= 0.0` at its existing place: the check is read before `tick_reaction` decrements `react`, so even the transition tick (`react > 0` decremented to `<= 0`) is skipped exactly as the bundle's `continue` skips it, and the stun and airborne ordering is unchanged.
2. The Grenadier cancel is not a general gun rule. It exists only at `:4960`; the shared ranged brain has none, so Soldier/Sniper are deliberately untouched.
3. Only the Flamethrower's empty shot skips the RNG draw. Grenadier and shared ranged both draw once, so their production formulas were already numerically exact (`4 * rng.range` and `2.4 * rng.range`); the change makes the Flamethrower fixed and drawless.

## Production changes

- `src/sim/step.rs`: the top reload tick is gated by `react <= 0.0`; the Grenadier cancel helper is called after the state write and before movement.
- `src/sim/attack.rs`: new `cancel_partial_reload_on_target`, Grenadier-only, skipping no target and Flee, cancelling only `reload > 0 && ammo > 0`.
- `src/sim/attack_fire.rs`: the empty-magazine branch now calls `empty_shot_reload`; that helper returns the fixed Flamethrower literal, else `reloadS * rng.range(0.9, 1.15)` with one draw, else refills a block with no reload.
- `src/sim/attack_fire_flame.rs`: `EMPTY_RELOAD = 2.2`, the `:4847` literal.
- `src/sim/determinism_tests.rs`: golden re-recorded, dated note added.
- `PARITY.md`: row 3 and the remaining-divergences paragraph updated with the same dated record.

## Tests

New `src/sim/reload_exactness_tests.rs` (8 tests, `step.rs`) and `src/sim/empty_shot_tests.rs` (3 tests, `attack_fire.rs`). They drive production `step::step` and `attack_fire::fire`, not copies:

- A reaction pause does not tick reload; the tick that expires the pause is still a pause; an armed gun ticks once the pause is over.
- A stunned gun keeps reloading (locks the bundle's reload-before-stun order).
- A target cancels a Grenadier partial reload, does not cancel an empty one, does not cancel a Soldier one, and no target leaves the Grenadier reload running.
- Flamethrower empty shot is exactly 2.2 and leaves the next RNG value untouched; Grenadier and Soldier empty shots equal `reloadS * rng.range(0.9, 1.15)` and consume exactly one draw, checked against a same-seed control world.

Targeted foreground runs, raw output (temp logs read back):

- `cargo test --lib reload_exactness`: 8 passed.
- `cargo test --lib empty_shot`: 4 passed (3 new plus magazine's `grenadier_empty_shot…`).
- `cargo test --lib magazine_reload`: 4 passed.
- `cargo test --lib attack_fire`: 19 passed.
- `cargo test --lib attack`: 55 passed.
- `cargo test --lib projectile`: 71 passed.
- `cargo test --lib state`: 46 passed.
- `cargo test --lib determinism`: 2 passed.
- `cargo test --lib battle`: 394 passed, 7 ignored.
- `cargo test --lib hold_alert`: 10 passed.
- `cargo test --lib snap_state`: 4 passed (demo fixtures).
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: finished with zero warnings.

## Golden reconcile

The reload gate changes step timing, so the golden trajectory moved from `e6fa44fa82807eb9` to `106da3fa2e348d2e` (40 units, 1200 ticks, `done=false`, `winner=None`, macOS aarch64). The dated note in `determinism_tests.rs` attributes it to the brain-phase reload tick: the drawing's reloading Soldier now pauses during reaction. The Flamethrower and Grenadier fixes do not touch that drawing (no such brush), and no assertion was relaxed.

## fail-on-old

Each mutation was applied alone, run foreground, and restored from a byte copy in the private temp directory; sha256 before and after matched every time. Runs were sequential.

| File | sha256 before/after | mutation | exact red result |
|---|---|---|---|
| `src/sim/step.rs` | `06493504d9a0cbf9247a125ca138f4a5172ca97966ad771465f63b4d3e4b73f7` (mutated `4086eda7d856048992565cc72d286a22e7295470cb9943eee531e9183970395a`) | `if w.units[i].react <= 0.0 {` -> `if true {` | `reload_exactness` 1 failed, 0 passed: `a_reaction_pause_does_not_tick_the_reload` FAILED at `reload_exactness_tests.rs:48` `assertion left == right failed: c3:6178-6181 continue skips the brain left: 0.98333335 right: 1.0` |
| `src/sim/step.rs` | `06493504d9a0cbf9247a125ca138f4a5172ca97966ad771465f63b4d3e4b73f7` (mutated `d132f1de457f5afdcf3f8adfcfa44bee71d9720c7568cc2d3ee82e4e2c2b6d05`) | removed the `cancel_partial_reload_on_target` call | `reload_exactness` 1 failed, 0 passed: `a_target_cancels_a_grenadier_partial_reload` FAILED at `reload_exactness_tests.rs:102` `assertion left == right failed: c3:4960 cancels while ammo > 0 left: 1.9833333 right: 0.0` |
| `src/sim/attack_fire.rs` | `60336472ba59505c257c5e190437a255587f2a1a609b0b91022437018b771544` (mutated `da633890584e6dc053c125d750f75b79abe199022fbea25b1978fe64195b9b0c`) | `return Some(flame_roll::EMPTY_RELOAD);` -> `return Some(p.reload() * w.rng.range(0.9, 1.15));` | `empty_shot` 1 failed: `flamethrower_empty_shot_reloads_exactly_two_point_two_without_a_draw` FAILED at `empty_shot_tests.rs:40` `assertion left == right failed: c3:4847 is the fixed literal left: 2.120486 right: 2.2` |

After every restore the targeted tests were re-run green.

## Line counts (`wc -l`)

```text
     340 src/sim/step.rs
     163 src/sim/attack.rs
     199 src/sim/attack_fire.rs
      35 src/sim/attack_fire_flame.rs
     140 src/sim/reload_exactness_tests.rs
      66 src/sim/empty_shot_tests.rs
     206 src/sim/determinism_tests.rs
     316 PARITY.md
```

`step.rs`, `determinism_tests.rs` and `PARITY.md` were already over the 200-line cap; their edits are minimal. All new files and the other changed files are under 200 lines.

## Changed files

- New: `src/sim/reload_exactness_tests.rs`, `src/sim/empty_shot_tests.rs`, `docs/reports/2026-12-23-reload-exactness.md`.
- Modified: `src/sim/step.rs`, `src/sim/attack.rs`, `src/sim/attack_fire.rs`, `src/sim/attack_fire_flame.rs`, `src/sim/determinism_tests.rs`, `PARITY.md`.
- Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified), `crops/` (untracked), the briefs (untracked).
