# contactSince and group-contact reactions

Branch `fix/contact-since`, cut from main content after the heard-march PR
(`6a94b32`). One tree, no worktree.

## Bundle lines verified

Read directly from `docs/research/assets/c3e6031.pretty.js`:

- `:2778-2779` allocate `contactSince`/`intelSince` as `Float32Array`, so a
  slot starts at 0. `create` (`:2806-2840`) sets `contactAge = 1/0` at `:2822`
  but never touches `contactSince`; the brief's suspicion was right and the
  earlier report's `:2822` reference was `contactAge`, not `contactSince`.
- `:2851` in `reportContact(g, x, y, n)`:
  `contactAge[g] > 2 && (contactSince[g] = n)`.
- `:2852-2862` the nearest-point guard runs only while
  `contactAge <= 0.5`, then stores `contactX/Y` and zeroes the age. The two
  tests are disjoint, so the clock write can never be combined with a
  refused point.
- `:6088` is the only `reportContact` call: `reportContact(g, x[C], y[C], t.time)`.
- `:5868` is the only `intelSince` write:
  `1 === hasIntel[g] && 0 === r && (intelSince[g] = time)`, where `r` is the
  previous `hasIntel` captured at `:5845`.
- `:11824` `l = 0.85`, the lane pull.
- `:11849-11878` `m(t, i, speed, memory)`: fresh contact
  (`contactAge < memory`) plus `time - contactSince >= reactTime` heads for
  `contactX/Y`; else intel plus `time - intelSince >= reactTime` heads for
  `intelX/Y`; else the velocity fallback at `speed`, only when `Advance` and
  above `0.3 * speed`; otherwise false. The chosen point is projected, refused
  inside 24 px (`< 576`), and approached at `speed`.
- `:11880-11892` `v`: lane projection, `o = point + (offset - along * dir) * 0.85`.
- `:11893-11902` `y`: the same projection for contact, then intel, then a target
  index.
- `:12918-12936` holds-ground Alert reaction:
  `g >= 0 && contactAge[g] < contactMemory && time - contactSince[g] >= reactTime`
  sets `Alert`, writes `face = atan2(contactY - y, contactX - x)` and returns.
- `:12348` (Soldier) and `:20459` (Sniper) `contactMemory: 4`; `:6935`
  `reactTime = reactionTime * range(0.4, 2)` at spawn.
- Module 440 exports `m` as `.a` (and `y` as `.b`). A scan of the whole bundle
  found `m` at 15 call sites in 13 modules: `1082:1781` (memory 6),
  `1149:4875` (4), `1149:5088` (4), `492:12937` (`contactMemory`),
  `511:13975` (5), `527:14805` (4), `528:15344` (6), `548:15722` (5),
  `548:15988` (5), `570:17583` (5), `575:19415` (4), `619:20895` (5),
  `621:21624` (6), `625:22321` (4), `627:22969` (4). `y` is called twice, both
  in module 1149 (`:5676`, `:5711`).

## Production changes

Ported exactly:

- `Cohort::contact_since` and `Cohort::intel_since` (`src/sim/world.rs`),
  defaulting to 0 like the Float32Array slots. `join_cohort` does not reset
  them, matching `create`.
- `formation_wheel::report_contact` now takes `now` and writes
  `contact_since` when `contact_age > 2` (`CONTACT_RESTART`), with
  `formation_sync` passing `w.time` (`:6088`).
- `cohort_intel::pass` captures the previous `has_intel` and stamps
  `intel_since = w.time` only on the 0 -> 1 edge (`:5868`).
- `step_move::hold_alert` ports the holds-ground Alert reaction, called from
  `step::step` when the unit has no target, is not fleeing and holds ground
  (only the Sniper). It writes `Alert` with the normal entry timer, faces the
  stored contact point with `det_atan2`, then brakes and integrates, matching
  the bundle's zeroed goal and return. `HOLD_CONTACT_MEMORY = 4.0` cites
  `:20459`.
- `cohort_intel::lane_point` and `cohort_intel::reaction_goal` are the exact
  pure readers of `v` and `m`.

Not wired, with exact evidence:

- `reaction_goal` is not called by the sim. `m`'s 15 call sites sit inside 13
  separate per-def brains, while this port has one central movement path
  (`step_move::move_by_state`) shared by every unit. Wiring it there would
  change units whose bundle brain never calls `m` (cavalry, necromancer, ants,
  giants), and the helper's false branch returns the unit to Idle, which would
  replace the port's deliberate enemy-centroid fallback (`battle.rs:87-107`)
  that keeps drawn teams converging. That is the brief's "broad AI rewrite
  that would change unrelated units" case.
- `y` (`:11893-11902`) stays unwired for the same reason: its two call sites
  are both in module 1149's own brain.
- The `contactMemory` values are weapon-block data, not a unit default: only
  the Soldier and Sniper blocks show 4, and the `m` call sites pass 4, 5 or 6.

## Tests

- `formation_contact_bundle_tests.rs`: `contact_since_stamps_only_after_two_seconds`
  (stamps at first contact, does not re-stamp while fresh, re-stamps past 2 s)
  and `contact_since_holds_between_half_and_two_seconds`.
- `cohort_intel_tests.rs`: `intel_since_stamps_only_on_the_acquisition_edge`
  (edge stamps, held intel does not, loss writes nothing, reacquisition stamps).
- `cohort_reaction_tests.rs` (new): contact goal after memory and reaction,
  velocity fallback inside the reaction delay, stale contact refusal, intel
  after its own reaction, contact priority over intel, fallback needs
  `Advance` and `0.3 * speed`, the strict 24 px deadband, the 0.85 lane
  projection, and the ungrouped control.
- `hold_alert_tests.rs` (new): Sniper alerts and faces the contact point;
  controls for a contact inside `reactTime`, a contact past the memory, a
  non-holds-ground Soldier, and an ungrouped Sniper.

Targeted runs (raw output), all green: `cargo test --lib cohort`,
`--lib formation`, `--lib hold_alert`, `--lib 'ai::'`, `--lib state`,
`--lib step_move`, `--lib battle` (394 passed, 7 ignored), `--lib golden`.

## fail-on-old

Each mutation was made alone, run, then restored from a byte copy. The
sha256 printed before and after each run is identical.

| Behaviour | Mutated line | Red output | sha256 |
|---|---|---|---|
| contact_since stamp | `c.contact_since = now;` -> self-assign | `contact_since_stamps_only_after_two_seconds` FAILED, `left: 0.0 right: 7.0` | `e8204ad4c8a6f921d2eaeb53fb619a21ce4d7cc3c21708d95760691814d2788e` |
| intel_since edge | `c.intel_since = now;` -> self-assign | `intel_since_stamps_only_on_the_acquisition_edge` FAILED, `left: 0.0 right: 5.0` | `1f4e7f6b6a4c8fcce7da07f3857763946d7136c196305d5d90f8eb9780c9afee` |
| holds-ground Alert | `hold_alert(w, i, dt)` -> `false` | `a_holds_ground_unit_alerts_and_faces_the_contact_point` FAILED, `left: 1 right: 3` | `0f791fbbebccf8194a8767eebc5aaafa2ff21645543a04363103f42e29fbe4e8` |
| reaction_goal gate | `contact_since >= u.react_time` -> `>= 1e9` | `a_reacted_fresh_contact_heads_for_the_contact_point` FAILED at `contact goal` | `1f4e7f6b6a4c8fcce7da07f3857763946d7136c196305d5d90f8eb9780c9afee` |

The first two runs also printed the expected `unused variable: now` and
`useless assignment` warnings from the mutation itself.

## Golden and determinism

Unchanged: `golden_trajectory_is_the_same_on_every_platform` passes with the
recorded `0x148fa57c4e25376f`, and `sim::battle::tests::sim_tests::determinism_1000`
passes inside the `battle` run. The golden drawing carries no Sniper and the
new timestamps do not steer movement, so no re-record was needed.

## Format and lint

`cargo fmt --check` clean (only the new test files needed a reflow, formatted
with `rustfmt` on those files alone). `cargo clippy --all-targets` finished with
zero warnings.

## Line counts (`wc -l`)

```
     177 src/sim/cohort_intel.rs
      94 src/sim/cohort_intel_tests.rs
     157 src/sim/cohort_reaction_tests.rs
     549 src/sim/step_move.rs
      72 src/sim/hold_alert_tests.rs
     123 src/sim/formation_wheel.rs
     137 src/sim/formation_sync.rs
     130 src/sim/formation_contact_bundle_tests.rs
     306 src/sim/step.rs
     297 src/sim/world.rs
```

New files are under 200. `step.rs`, `step_move.rs` and `world.rs` were already
over the cap and grew by 10, 40 and 8 lines respectively.

## Changed files

- `src/sim/world.rs`, `src/sim/formation_sync.rs`, `src/sim/formation_wheel.rs`,
  `src/sim/cohort_intel.rs`, `src/sim/step.rs`, `src/sim/step_move.rs`
- `src/sim/cohort_intel_tests.rs`, `src/sim/formation_contact_bundle_tests.rs`
- `src/sim/cohort_reaction_tests.rs` (new), `src/sim/hold_alert_tests.rs` (new)
- `PARITY.md` (two paragraphs corrected)
- `docs/reports/2026-12-23-contact-since.md` (this report)

Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified)
and `crops/` (untracked).

## Factual corrections

- The earlier record that `contactSince` has "no port consumer" and that
  adding it "would change broad AI movement" is half wrong: the holds-ground
  Alert reaction is a bounded consumer, now ported. Only the `m` movement
  helper is the broad one.
- `:2822` is `contactAge = 1/0`; `contactSince` has no init at all.

## Remaining blockers

- Wiring `m`/`y` into production movement would need a per-brain equivalent
  (the port has no per-def brain dispatch), otherwise every unit changes.
- Full gate (`scripts/gate.sh`) left to the coordinator.
