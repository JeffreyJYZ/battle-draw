# Fix Sniper post-hold_alert fallthrough and Grenadier magazine/reload data

Branch `fix/sniper-grenadier` cut from `0e7cd05`, one tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`. Every cited bundle line was read directly in this session before editing. Files changed are limited to the source/test/data/PARITY changes listed below plus this report; the pre-existing modified HUD report, `crops/` and this task's brief were not touched.

## Bundle evidence

### Sniper post-`hold_alert` fallthrough

The shared ranged brain `L` (module 492, `:12873-12943`) ticks reload at its top (`:12876-12878`), clears `goalX/goalY` and sets `face = NaN` (`:12879-12881`), then handles stun and Flee before the target branch. With no target (`h < 0`) the branch at `:12918-12942` is exact:

- Holds-ground branch calls the inline group-contact reaction helper (`:12920-12933`), which returns true only with a valid group, `contactAge < memory` and `time - contactSince >= reactTime`, after setting `Alert` and facing the stored contact point; a true result returns from the brain at `:12936`.
- When that reaction declines, or for a non-holds-ground body whose `m` call declines, the brain falls through to `O(t,i)` (`:12938`; helper at `:12795-12797` clears cover, a field this port does not carry), `state = Idle` (`:12939`), and `u.ammo[i] < n.magazine && u.reload[i] <= 0 -> u.reload[i] = n.reloadTime` (`:12940-12942`).
- Sniper's weapon tables `y` and `w` (`:20440-20462`) declare `magazine: 5`, `reloadTime: 3.6`, `contactMemory: 4`, `holdsGround: true`. Its brain reaches `L` through `Object(f.f)(t,i,dt,S, e>=1 ? w : y)` at `:20645`; both `w` and `y` carry the same 5/3.6 values.

Production before this fix returned early from `step::step` only when `hold_alert` was true. On a declined reaction a targetless Sniper kept the generic state machine's `Advance`, could turn toward and walk to the centroid goal, and never ran the reload gate. The fix calls `contact_reaction::hold_fallthrough` from `step.rs` after `hold_alert` returns false, which writes `Idle` (resetting `state_time` and setting the Idle timer only when the state changes) and applies the shared ranged magazine gate from the unit's projectile block (`ammo < 5 && reload <= 0 -> reload = 3.6`). Execution then reaches the normal Idle branch of `step_move::move_by_state`, which brakes and integrates with facing unchanged; it never turns toward the centroid goal. A true `hold_alert` still returns before the gate. `HOLD_PATIENCE` and the target branches for a holds-ground Sniper are unchanged. `contact_false::fallback` now shares `ranged_idle_reload` for the Soldier false-branch gate; that refactor preserves the existing Soldier 8/2.4 behavior.

### Grenadier magazine and reload values

The bundle Grenadier config `Ne` (`:4899-4943`) has no `projectile`, `magazine`, `reloadTime`, `reloadS`, `range` or `projectileSpeed` field; the magazine and reload numbers are code literals in its init and brain:

- `init` sets `u.ammo[i] = 6` (`:4942`) and cooldown `1.7 * rng.next()`.
- The brain's reload tick refills `u.ammo[i] = 6` when the timer reaches zero (`:4948`).
- A target re-entry cancels a running reload when `ammo > 0` (`:4960`).
- The empty-magazine shot starts `reload = 4 * rng.range(0.9, 1.15)` (`:5030-5032`).
- The no-target false branch is the literal gate `ammo < 6 && reload <= 0 -> reload = 4` (`:5088-5090`), already mirrored in `contact_false.rs`.

`assets/data/unit-stats.json` line 6 previously carried `"ammo":90,"reloadS":2.2` and `"special":"grenade blast; ammo 90; reload 2.2s"` for Grenadier, identical to Flamethrower's values. It now carries `"ammo":6,"reloadS":4`, `"special":"grenade blast; ammo 6; reload 4s"`, and notes citing `:4942`, `:4948`, `:5032`, `:5090` and the absence of a bundle projectile block. No other field or unit row changed. `mk_unit` and `spawn_unit::push_unit` read `projectile.magazine()` so Grenadier now starts at 6; `attack::tick_reload` refills 6; `attack_fire::fire` uses `reload * rng.range(0.9, 1.15)` on an empty magazine, which with `reloadS = 4` matches the bundle's `4 * rng.range(0.9, 1.15)`. Flamethrower remains 90/2.2 (bundle init `:4810`, refill `:4816`, empty-shot `:4847`, false gate `:4877`) and Soldier remains 8/2.4 (bundle `:12341-12342`, empty-shot `:12948`, false gate `:12940-12942`).

## Factual errors and remaining divergences found

1. The brief asks to verify the bundle's Grenadier projectile config (`magazine`, `reloadS`, etc). No such config block exists in `Ne` (`:4899-4943`); 6 and 4 are literals at `:4942`, `:4948`, `:5032`, `:5090`. The JSON fields are the port's representation of those literals, not extracted config keys.
2. Existing Grenadier `projectile.speed:190` is not a bundle launch speed. `190` is `Ee.tossSpeed` in the blast descriptor (`:4889`). The Grenadier launch computes flight time `x = je + dist*Te = 0.45 + dist/420` (`je`/`Te` at `:4895-4896`, used `:5059`, velocity `:5065-5066`). Changing launch physics was outside this data-only item; this remains an existing divergence and is flagged rather than silently changed.
3. The bundle Grenadier cancels a running reload when a target is present and `ammo > 0` (`:4960`). Production has no matching cancel path in `step`/`attack`; a partial-magazine reload started by the false-branch gate therefore runs out its timer after a target reappears. This is a pre-existing path difference, not part of the 90/2.2 data corruption, and is recorded as a remaining gap.
4. The bundle Flamethrower empty-shot reload is fixed at `2.2` (`:4847`), while the shared production `attack_fire::fire` applies `p.reload() * rng.range(0.9, 1.15)` to every gun. Flamethrower's tracked 90/2.2 data is exact and unchanged; the empty-shot path difference is pre-existing and recorded here.
5. The bundle ticks reload inside each brain (`:12876-12878` shared, `:4946-4948` Grenadier, `:4814-4816` Flamethrower), after the outer reaction-pause gate (`:6178-6181`), while production's `attack::tick_reload` runs at the top of `step::step` before the reaction pause. This pre-existing ordering difference was observed while verifying reload timing and is not changed here.
6. `docs/reports/2026-12-23-m-false-branch.md` §4 described Sniper as "kept as the existing advancing hold divergence and is not wired". The deliberate advancing-hold divergence is `HOLD_PATIENCE` for a Sniper with a target outside range (`step_move.rs:498-517`); it remains untouched. The no-target post-`hold_alert` fallthrough was a separate missing Idle/reload port and is now wired. The stale `ground_state` doc in `step_move.rs` that claimed targetless Advance brings a Sniper into sight range was corrected, and the matching `step.rs` comment now records the Idle override.

## Production changes

- `src/sim/contact_false.rs`: added `ranged_idle_reload` (shared `:12940-12942` magazine gate) and `hold_fallthrough` (Idle plus gate); Soldier false branch now calls the shared gate.
- `src/sim/contact_reaction.rs`: exposed `hold_fallthrough`, delegating to `contact_false::hold_fallthrough`.
- `src/sim/step.rs`: holds-ground targetless branch now calls `hold_fallthrough` when `hold_alert` declines; comment updated.
- `src/sim/step_move.rs`: comment on `ground_state` updated only; no logic change.
- `src/sim/attack_fire.rs`: wired the new `magazine_reload_tests` module.
- `assets/data/unit-stats.json`: Grenadier `ammo` 90 -> 6, `reloadS` 2.2 -> 4, special/notes corrected; no other unit changed.
- `PARITY.md`: row 3 and the remaining-divergences paragraph record the Sniper fallthrough, Grenadier 6/4 correction, exact Flamethrower/Soldier values, and the remaining reload/launch divergences.

## Tests

New `src/sim/magazine_reload_tests.rs` (91 lines) drives production paths: exact Grenadier 6/4 plus Flamethrower 90/2.2 and Soldier 8/2.4 data, initial ammo through both `mk_unit` and `push_unit`, Grenadier empty-shot reload `4*rng.range(0.9,1.15)` and 6-round refill, and targetless Grenadier production `step` false gate at 5/6 ammo. `src/sim/hold_alert_tests.rs` (164 lines) adds production `step` tests for Idle/reload/brake/facing on decline, all three decline reasons (stale contact, pre-reaction, ungrouped), full and running-reload controls, the 3.6 s countdown and 5-round refill, and the successful-`hold_alert` no-reload control.

Two existing live-battle tests relied on the old targetless Sniper advancing to meet enemies. They were updated as fixtures with dated comments, with no assertion relaxed:

- `src/sim/stance_tests_live.rs`: `a_live_battle_stops_a_sniper_and_lets_it_go_prone` now moves the right Sniper rank to x = 700 (480 px from the left rank, inside 500 px sight) so the hold and prone path is still reached.
- `src/audio/tests/route_battle.rs`: demo Sniper rows moved to x 360-500 and x 700-840 so both sides acquire and re-acquire within sight after their first targets fall; the test still asserts `Screen::Result`, exactly one Win voice, pan rules, deaths <= kills, and non-empty Shot voices.

Targeted foreground tests, raw output redirected to temp logs and read back:

- `cargo test --lib hold_alert`: 10 passed, 0 failed.
- `cargo test --lib magazine_reload`: 4 passed, 0 failed.
- `cargo test --lib contact`: 74 passed, 0 failed.
- `cargo test --lib projectile`: 71 passed, 0 failed.
- `cargo test --lib attack_fire`: 16 passed, 0 failed.
- `cargo test --lib determinism`: 2 passed, 0 failed (`golden_trajectory_is_the_same_on_every_platform` and `determinism_1000`).
- `cargo test --lib battle`: 394 passed, 0 failed, 7 ignored.
- `cargo test --lib sniper`: 18 passed, 0 failed.
- `cargo test --lib battle_routes_events_to_the_mixer`: 1 passed.
- `cargo test --lib a_live_battle_stops_a_sniper_and_lets_it_go_prone`: 1 passed.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: finished with zero warnings.

Golden: digest remains `0xe6fa44fa82807eb9` and the test passed without re-recording. The golden drawing has no Sniper or Grenadier, so neither intended change touches it; the two determinism tests are green.

## fail-on-old

Each mutation was applied alone, run foreground, then restored from a byte copy in the private temp directory; sha256 before and after matched every time. Mutations ran sequentially. The first `sd` attempt without `-s` matched nothing (sha unchanged, test green) and was redone with `sd -s`.

| File | fixed sha256 before/after | mutation | exact red result |
|---|---|---|---|
| `src/sim/step.rs` | `b08726f6aa25998c972ca5566d766db087cd7b64795c5198d28f018e8394ac8e` (mutated `e7bacc0b3a960b3401ae95edee867ad8f3f1cacbe5226b0438db5da229bfbfc9`) | replaced `super::contact_reaction::hold_fallthrough(w, i);` with a comment | `hold_alert` 4 failed, 6 passed: `a_declined_hold_contact_falls_through_to_idle_reload_brake_and_keeps_facing` FAILED at `hold_alert_tests.rs:90` `assertion left == right failed: not Idle left: 1 right: 0`; `every_declined_hold_reason_falls_through_to_idle_and_reload` FAILED at `:111` `case 4.5/2/0 left: 1 right: 0`; `the_hold_fallthrough_reload_gate_only_starts_below_five_with_no_reload_running` FAILED at `:121` `left: 1 right: 0`; `the_hold_fallthrough_reload_timer_runs_three_point_six_seconds_and_refills_five` FAILED at `:142` `left: 0.0 right: 3.6` |
| `src/sim/contact_false.rs` | `77044c45743072cf3a897848097dcf432fef099819fd5b78ba4333dbb32ca974` (mutated `5f90849d605cc827a7a8ca59d3fc362cfaf889f0ec043c47da0f9564ee33c0f6`) | `w.units[i].reload = p.reload();` -> `w.units[i].reload = 0.0;` | `hold_alert` 3 failed, 7 passed: `a_declined_hold_contact_falls_through_to_idle_reload_brake_and_keeps_facing` FAILED at `:92` `magazine reload gate missed left: 0.0 right: 3.6`; `the_hold_fallthrough_reload_timer_runs_three_point_six_seconds_and_refills_five` FAILED at `:142` `left: 0.0 right: 3.6`; `every_declined_hold_reason_falls_through_to_idle_and_reload` FAILED at `:112` `case 4.5/2/0 left: 0.0 right: 3.6` |
| `assets/data/unit-stats.json` | `08ee06a18783bd6746fa1d607f600e01a3e16aafbcae4acffd7ae730f1d77fd7` (mutated `33a5cf28a7190a1f13343a616fc5cb9a9a7d1f0051d08be358ab87a0993c216c`) | `"ammo":6,"reloadS":4` -> `"ammo":90,"reloadS":2.2` | `magazine_reload` 3 failed, 1 passed: `grenadier_magazine_and_reload_match_the_bundle_six_and_four` FAILED at `magazine_reload_tests.rs:23` `c3:4942 init ammo, :4948 refill left: 90.0 right: 6.0`; `spawned_brushes_start_with_their_block_magazines` FAILED at `:37` `Grenadier mk_unit ammo left: 90.0 right: 6.0`; `grenadier_empty_shot_reloads_for_four_seconds_jittered_and_refills_six` FAILED at `:66` `empty-shot reload 4*rng.range(0.9,1.15) got 2.3602138` |

All three restores matched their fixed sha256 exactly: `step.rs` `b08726f6...`, `contact_false.rs` `77044c45...`, `unit-stats.json` `08ee06a1...`.

## Line counts (`wc -l`)

```text
     321 src/sim/step.rs
     600 src/sim/step_move.rs
     151 src/sim/contact_false.rs
     150 src/sim/contact_reaction.rs
     180 src/sim/attack_fire.rs
     164 src/sim/hold_alert_tests.rs
      91 src/sim/magazine_reload_tests.rs
     123 src/sim/stance_tests_live.rs
     125 src/audio/tests/route_battle.rs
      24 assets/data/unit-stats.json
     316 PARITY.md
```

`step.rs`, `step_move.rs` and `PARITY.md` were already over the 200-line cap; their edits were minimal. All new and other changed files are under 200 lines.

## Changed files

- New: `src/sim/magazine_reload_tests.rs`, `docs/reports/2026-12-23-sniper-grenadier-fixes.md`.
- Modified: `src/sim/step.rs`, `src/sim/step_move.rs`, `src/sim/contact_false.rs`, `src/sim/contact_reaction.rs`, `src/sim/attack_fire.rs`, `src/sim/hold_alert_tests.rs`, `src/sim/stance_tests_live.rs`, `src/audio/tests/route_battle.rs`, `assets/data/unit-stats.json`, `PARITY.md`.
- Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified), `crops/` (untracked), `docs/briefs/2026-12-23-sniper-grenadier-fixes.md` (untracked).

No commits, pushes, background shells, GUI probes, full gate or `scripts/gate.sh` were run. Temp logs and byte copies were removed after recording.
