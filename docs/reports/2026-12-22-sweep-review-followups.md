# Final sweep review follow-ups: threat props, contact range, `contactSince`, `marching`

Date 2026-12-22. Branch `fix/sweep-review-followups`, one shared tree, no worktree.
Addresses findings 2, 4, 5, 6 and 7 of `docs/reports/2026-12-22-sweep-fix-review.md`.
No commit or push. Full gate left to the coordinator.

## Bundle evidence (re-read from `docs/research/assets/c3e6031.pretty.js`)

All five findings' bundle citations check out.

- **Finding 4, `zt`.** `:4340-4386` walks the faction mask with no prop test. The
  only skips are `t === i` (`:4364`) and `m >= 12100` (`:4368`); strength is
  `O.c[d[t]].strength` (`:4370`). The hill is `AntHill`, strength 1000 in this
  port (`defs_table.rs:121`), so it is a large ordinary contributor.
- **Finding 5, `markEngaged`.** `f = u.radius[i] + u.radius[n] + 14` and
  `if (d <= f + 10)` (`:5631-5632`), so contact is `radius[i] + radius[n] + 24`,
  inclusive. Two 8.63 radii give 41.26 px. The 90 px test is the separate Charge
  emit gate `d < 90` at `:5620-5623`. `markEngaged` only bumps `contactNow`
  (`:2864-2866`), and `groups.update` turns that into `inContact` at `:2920`.
- **Finding 6, `contactSince`.** Set at `:2851` (`contactAge[g] > 2 &&
  (contactSince[g] = n)`), read in the contact-point movement helper at
  `:11858` and in the holds-ground Alert reaction at `:12926`.
- **Finding 2, `marching` reads.** `:5683` (Roman Advance/Idle and front
  facing), `:8421` (heard-march footstep skip), `:8622` (Roman marching count
  feeding `marchHeard`), `:23838-23845` (animation stamp timing) and `:23938`
  (walk stride phase). All confirmed.
- **Finding 7.** Correct: `spawnUnit` writes `u.faction[i] = d >= 0 && Mt.a(t)
  ? d : l.faction` (`:6920`), and `Mt.a` is true whenever the definition's
  faction is not Props/Strays (`:14220-14223`). The enemy mask excludes only
  Props and Strays (`:10595-10599`).

## Production changes

### Finding 4: `ai::threat` counts hills

`src/sim/ai.rs:196` dropped `u.is_prop()` from the skip, matching `zt`'s
mask walk. The doc comment now states the bundle has no prop test. A hill now
enters the ally or enemy strength sum by team, exactly as any body does.

New `src/sim/ai_threat_tests.rs` (68 lines), registered from `ai.rs`:

- `an_enemy_hill_feeds_threat_and_odds`: an enemy hill raises `threat.total`,
  `odds` and the directional `x` over the no-hill control.
- `an_own_team_hill_feeds_the_denominator_only`: an own-team hill leaves
  `threat.total` unchanged and lowers `odds`.

One wording note on the brief: the own-team hill *does* move `odds`, because it
adds to `zt`'s denominator (`_ += j`, `:4371-4373`). It adds nothing to the
directional `threat` sums. The test asserts exactly that split.

### Finding 5: `in_contact` uses the body-contact ring

`src/sim/formation_sync.rs:20` no longer reuses `charge::CHARGE_RANGE`.
`in_contact` is set when `dx*dx + dy*dy <= contact*contact` with
`contact = u.radius + v.radius + 24.0`, the bundle's inclusive `markEngaged`
distance. `charge.rs` and its 90 px emit range are untouched.
`formation_contact_bundle_tests::contact_ring_is_the_two_radii_plus_24` pins
41.26 px for two 8.63 radii, just inside and just outside.

Existing wheel/marching fixtures all sat at 10, 30 or 300 px, so none relied on
the 41-90 px band; they pass unchanged.

### Finding 6: `contactSince` not ported, documented

Production has the *per-unit* reaction (`react_time` stamped in
`battle_setup.rs:38-43`, `tick_reaction` at `ai.rs:86-102`), but no group-contact
reaction consumer: `rg contact_since|contactSince|contactAge|contact_age src`
finds only the formation fields, and nothing reads a contact point to gate
movement or Alert. Adding `contact_since` would be dead state, so the
`report_contact` doc in `formation_wheel.rs` now says `:2851` is not ported, and
PARITY section 9 records the divergence.

### Finding 2: `marching` consumers not ported, documented

Every bundle consumer was checked against production (`rg marching src`):

- `:5683` Roman Advance/Idle and front facing: the port has no drilled-unit
  brain; `marching` is never read outside the wheel and the charging clear.
- `:8421` / `:8622` heard-march audio: no `marchHeard` state exists in the port,
  and the audio is synthesised.
- `:23838-23845` stamp timing and `:23938` stride phase: the port's animation has
  no group-marching read or stamp state.

Implementing the Roman brain or the animation stride override would touch
systems outside this brief and destabilise them, so none was ported. The
`Cohort::marching` doc in `world.rs` now says it is internal wheel state, and
PARITY section 9 lists each unported consumer. It is not implied to be fully
consumed. The wheel's own transitions stay pinned by `formation_wheel_tests`.

## Fail-on-old, sequential

Run one change at a time with the fix reverted and the new test present, then
restored byte-identically.

1. `ai.rs` length 282, sha256
   `386470d589d9cb64980afc0599d41687476c8c3d441302995a0cc2fe94b6e686`.
   With `|| u.is_prop()` restored, `cargo test --lib sim::ai::threat_tests`
   exited `101`:

   ```
   enemy hill did not add threat: 0.5454545 vs 0.5454545
   own hill did not lower odds: 0.5454545 vs 0.5454545
   test result: FAILED. 0 passed; 2 failed
   ```

   Restored from a same-hash backup: sha256
   `386470d589d9cb64980afc0599d41687476c8c3d441302995a0cc2fe94b6e686`,
   282 lines, byte-identical.
2. `formation_sync.rs` length 129, sha256
   `bf0a46a564eff1520a18136c7ecce050ce015e22dc39b9ecd78b956ae1dae54d`.
   With the 90 px ring restored,
   `cargo test --lib sim::formation::tests::contact_bundle::contact_ring`
   exited `101`:

   ```
   just outside 41.260002 px
   test result: FAILED. 0 passed; 1 failed
   ```

   Restored from a same-hash backup: sha256
   `bf0a46a564eff1520a18136c7ecce050ce015e22dc39b9ecd78b956ae1dae54d`,
   129 lines, byte-identical.

## Targeted runs (raw logs redirected to files, never filtered)

After the restores: `ai` 26 passed, `formation` 27 passed, `flock` 0 matched
(its tests live under `sim::ai::flock_tests` and ran in the `ai` log),
`charge` 3 passed, `combat` 4 passed, `battle` 159 passed / 3 ignored,
`determinism` 1 passed. `cargo fmt --check` exit 0 after `cargo fmt`.
`cargo clippy --all-targets` exit 0 with no warnings.

## Golden

`determinism` passed, so the golden trajectory digest is unchanged and no
re-record was needed.

## Exact sizes

```
 282 src/sim/ai.rs
  68 src/sim/ai_threat_tests.rs
 129 src/sim/formation_sync.rs
 116 src/sim/formation_wheel.rs
  97 src/sim/formation_contact_bundle_tests.rs
 281 src/sim/world.rs
 297 PARITY.md
```

`ai.rs` and `world.rs` were already over 200 lines and got minimal edits; every
other changed or new file is under the cap.

## Changed files

- `src/sim/ai.rs` - prop skip removed, doc, test module.
- `src/sim/ai_threat_tests.rs` - new.
- `src/sim/formation_sync.rs` - contact ring.
- `src/sim/formation_contact_bundle_tests.rs` - boundary test.
- `src/sim/formation_wheel.rs` - `contactSince` doc.
- `src/sim/world.rs` - `marching` doc.
- `PARITY.md` - section 9 note for all four divergences/changes.
- `docs/reports/2026-12-22-sweep-review-followups.md` - this report.

Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified),
`crops/` (untracked).

## Finding 7 correction

The nearest-enemy report's faction sentence is self-contradictory: `spawnUnit`
overrides the definition faction with the team value whenever the definition is
not Props/Strays (`c3:6920`, `:14220-14223`), so the hill's runtime faction is
its colony's team rather than `Ants`; it is targetable because the enemy mask
excludes only Props and Strays (`:10595-10599`).

## Left to the coordinator

- Full gate / `scripts/gate.sh` was not run, per the brief.
