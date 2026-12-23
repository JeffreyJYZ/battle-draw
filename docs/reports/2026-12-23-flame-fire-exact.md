# Flamethrower launch closure exactness

2026-12-23. Branch `fix/flame-fire-exact` (based on `39083de`), one tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js` (`c3`), every cited line read directly in this session. No full gate, no `scripts/gate.sh`, no GUI launch, no background shell, no commit or push.

## 0. Bundle evidence

`Flamethrower.brain` target branch, closure `c3:4844-4871`:

- `:4846` `cooldown > 0 || reload > 0` returns.
- `:4847` an empty magazine sets `reload = 2.2` and returns, no draw.
- `:4848` `|angleDiff(u.heading, e)| > 0.3` returns, where `e` is the lead angle `h`.
- `:4835-4836` `l = min(r / 300, 0.3)`, `h = atan2(o + vy*l, n + vx*l)`, a cap the shared brain `N` does not have (`:12904` is `d / projectileSpeed`).
- `:4849` `a = e + 0.22 * rng.tri()`.
- `:4850` `n = 300 * rng.range(0.85, 1.1)`; `:4859` `life = 0.5 * rng.range(0.85, 1.1)`. Draw order is tri, range, range.
- `:4854-4856` spawn at `x + cos(a)*r*1.7, y + sin(a)*r*1.7`: both axes from the drawn angle, no height term.
- `:4854-4865` damage literal `2`, faction, owner, gen, kind `Flame`.
- Spawn defaults `:12697-12723`: apex 0, blast 0, bounces 0, trail 0, scale 1, pen 1, passed -1.
- `:4866` `t.fields.splat(k.b, u.x[i], u.y[i], 0.03, 180)`. `k.b` is the shared noise layer, the same enum member as `c.b` at the shot (`:11493`) and the explosion (`:11183`), ported as `FearField::splat_noise` (`fear.rs:106-109`).
- `:4867` `ammo--`; `:4868` `sounds.emit(X.d.Flame, x, y, 1, type)`; `:4869` `attack = 1`; `:4870` `cooldown = Ae`, `Ae = 1/30` (`:4766`).
- The route at `:7536-7541` returns `[]` for a Flamethrower `Flame`, so that event is emitted but silent; only the held flame bed is heard.

## 1. Factual corrections

1. **Brief item 11, "alight true", is not the bundle.** `spawn` initialises `alight = 0` (`:12708`) and the flame closure never sets it. `c3:1986` is inside `et`, the Dragon's fireball (called at `:1640` with 560 speed, 6 damage, scale 1.8, rise, alight), not the Flamethrower. The port still sets `alight: true` because its flame hit path (`projectile_flame.rs`) is written around the alight arm; correcting that hit path is a separate change outside this brief. The launch test no longer cites `:1986`.
2. **Brief item 15, `stats.shots++` and `firedAt = time`, are absent from the bundle closure.** `:4866-4870` has neither, unlike the shared shot (`:11492`, `:11495`). The port follows the bundle and a test pins both unchanged.
3. **Brief item 15, "remove draw when absent" for shared guns, would break exactness.** `N` always evaluates `rng.next() * cooldownJitter` (`:12956`), so the shared path keeps its unconditional draw; only the flame path draws none.
4. **`docs/reports/2026-12-17-flame-alight-half-damage.md` §0.1 is wrong** where it says `c3:1986` sets alight in the Flamethrower's own spawn. It is the Dragon's fireball. Its alight hit law is therefore not proven by the bundle for flames.
5. **`docs/reports/2026-12-23-flame-wet-gate.md` "Mismatches observed" item 4 is wrong** where it says the `t.fields.splat(k.b, ...)` field has no port counterpart. The noise layer exists and is now splatted with the exact 0.03/180 at the body. Its items 1 and 2 (jitter draw, dry pose before gates) are fixed here.
6. **`attack_fire_geometry.rs`'s "the Flamethrower keeps the extracted 1.6"** no longer applies to the flame, which has its own 1.7 muzzle with no height. The helper still serves the other brushes.
7. **`attack_fire_tests.rs`'s module doc** claimed every projectile emits `Shot`; corrected, a flame emits only `Flame`.

## 2. Production changes

- `src/sim/attack_fire_flame.rs` (131 lines): new `launch` is the exact closure. It runs the reload and empty (fixed 2.2) gates, the capped lead, the 0.3 aim gate, the angle roll, the two independent speed/life rolls, the 1.7 radius muzzle on both axes, a projectile with the bundle spawn defaults (damage 2, pen 1, blast 0, apex 0, trail 0, bounces 0, scale 1), the noise splat 0.03/180 at the body, `ammo--`, the `Flame` sound at size 1, the pose, and `cooldown = 1/30`. Constants carry the bundle values.
- `src/sim/attack_fire.rs` (168 lines): `fire` sends the Flamethrower to `launch` before any shared work. The dead flame branches (raw spread, own rolls, fixed damage, alight, `Flame` beside `Shot`) are removed from the shared path. The shared path keeps its `Shot`, its 0.4 noise splat and its unconditional cooldown draw. The launch pose is now written after the gates for shared guns too (`:11494`).
- `src/sim/attack.rs` (181 lines): the pre-gate pose write now covers only non-projectile (melee and infect) paths; a projectile brush poses from its launch closure.
- `assets/data/unit-stats.json`: Flamethrower `attackCooldownS` 0.0333 to 0.033333335 (the f32 nearest 1/30, verified by `Math.fround`) and notes now cite the capped lead, muzzle, noise, sound, pose, fixed cooldown and the absent shots/firedAt.

## 3. Tests (production paths)

New `src/sim/attack_fire_flame_launch_tests.rs` (174 lines), declared from `attack_fire_flame.rs`, plus additions to `attack_fire_flame_tests.rs`:

- `the_launch_is_the_bundle_closure_exactly`: a 400 px moving target where capped and uncapped lead differ by more than 0.3; pins the capped aim, the tri/range/range values against a cloned stream, damage, owner, team, spawn defaults, muzzle both axes (a height term fails), the fixed cooldown and the exact draw count and order.
- `the_noise_splat_is_the_bundle_point_oh_three_at_one_eighty`: the fear layer after `fire` equals a control splatted 0.03 at 180 at the body, at four sample points.
- `the_pose_is_set_only_on_a_real_launch`: launch poses; empty, held aim and running reload do not, and each draws no RNG.
- `the_launch_counts_no_shot_and_stamps_no_fired_at`: `stats.shots` and `fired_at` unchanged.
- `the_closure_runs_through_attack_ctx_at_thirty_a_second`: one launch through `attack_ctx`, then the 1/30 cooldown holds the next 1/60 tick.
- `a_soldier_shot_keeps_its_jitter_draw_noise_and_pose` and `the_json_row_pins_the_exact_closure_values` in `attack_fire_flame_tests.rs` (127 lines).

Every oracle is an independent bundle literal, not the production constant, so a constant mutation is caught. The first draft imported the constants and a muzzle mutation passed; the oracles were rewritten before the fail-on-old runs.

Targeted foreground runs, raw output redirected to a temp log and read back:

- `cargo test --lib attack_fire`: `27 passed; 0 failed`.
- `cargo test --lib -- flame muzzle empty_shot magazine`: `66 passed; 0 failed`.
- `cargo test --lib -- battle demo app_view determinism`: `431 passed; 0 failed; 7 ignored`. The golden digest did not move.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: exit 0, zero warnings.

## 4. Fail-on-old

Each mutation ran alone, sequentially, with the production file copied to a private temp dir first and restored from that byte copy after the run. SHA-256 before and after:

| File | fixed sha256 (restored) | mutation | red result |
|---|---|---|---|
| `src/sim/attack_fire.rs` | `e985749efa51c7e40de1a556477bbb3c1a3786d0313f24ce7dea435e1e6acc6f` | flame branch condition forced false | `attack_fire_flame::launch_tests` 4 failed, 1 passed (`the_launch_is…`, `the_noise_splat…`, `the_pose_is…`, `the_launch_counts…`) |
| `src/sim/attack_fire_flame.rs` | `e8618a2fe42ff6d2a123fac442c732fc13f5a86900fa3a36120ca925dc8fddbd` | `FLAME_MUZZLE` 1.7 to 1.6 | `the_launch_is_the_bundle_closure_exactly` FAILED at `muzzle x 413.7166` |
| `src/sim/attack_fire_flame.rs` | `e8618a2f…` | `FLAME_NOISE` 0.03 to 0.4 and radius 180 to 260 | `the_noise_splat…` FAILED, `noise at 400,400` |
| `src/sim/attack_fire_flame.rs` | `e8618a2f…` | `FLAME_COOLDOWN` 1/30 to 0.0333 | `the_launch_is…` and `the_closure_runs…` FAILED; the JSON pin passed, as it pins data only |
| `src/sim/attack_fire_flame.rs` | `e8618a2f…` | pose write replaced with `let _ = 1.0;` | `the_pose_is…` FAILED, `a launch takes no pose` |
| `src/sim/attack_fire_flame.rs` | `e8618a2f…` | lead cap removed | `the_launch_is…` FAILED |
| `src/sim/attack_fire.rs` | `e985749e…` | shared cooldown jitter draw removed | `a_soldier_shot_keeps…` FAILED, `shared cooldown jitter draw lost: 1.4` |

After the last restore both fixed files matched their recorded sha256, `cargo test --lib attack_fire` was green again (27 passed) and `cargo fmt --check` was clean.

## 5. Remaining divergences

- The port has one `facing` where the bundle has `heading` and `face` (PARITY row 28). The bundle's flame gate compares `heading` to `h` right after `face = h`, so it can hold while the body turns; the port's single facing is the value just written by `face_enemy`, which still uses the shared uncapped lead (`ai.rs:270-277`). The shot itself now uses the capped lead.
- `Projectile.alight` is true at launch while the bundle spawn default is 0, and the flame hit path runs the alight arm (chance `2.5*flammability`, 6.4 s, push, half damage) where the bundle's non-alight flame would run `B.j(t,n,W.a,1)` (chance 1, 4 s, no push) and zero its damage after the first hit (`:3644-3661`). Recorded, not changed.

## 6. PARITY

Row 3 (`match`) records the closure and keeps its status; the remaining-divergences paragraph records the new state and the shared draw that stays. No row, count or bucket moves.

## 7. Changed files and line counts

```text
     168 src/sim/attack_fire.rs
     131 src/sim/attack_fire_flame.rs
     181 src/sim/attack.rs
     116 src/sim/attack_fire_tests.rs
     127 src/sim/attack_fire_flame_tests.rs
     174 src/sim/attack_fire_flame_launch_tests.rs (new)
     181 src/sim/flame_wet_tests.rs
```

`attack.rs` was already over 200; its edit is minimal. Every new file is under 200 lines. `PARITY.md`, `assets/data/unit-stats.json` and this report are the only other writes. `docs/reports/2026-12-14-hud-pass.md` (pre-existing modified) and `crops/` (untracked) were not touched, nor were any brief, other report, Cargo file, vendor tree or visual asset.
