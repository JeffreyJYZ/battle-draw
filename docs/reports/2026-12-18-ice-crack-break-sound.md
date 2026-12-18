# 2026-12-18: ice crack and break sound bridge

Implementation of `docs/briefs/2026-12-18-ice-crack-break-sound.md` on PR #186 head
`04c888c` (now merged to `main` as `971d88a`; HEAD here `b888a99`).

## 1. Production summary

Two new `Sfx` variants bridge the already-routed `Event::IceCrack` / `Event::IceBreak`
(`audio/catalog.rs:25-26`, `route.rs:234-241`) onto the ring. `IceField::harm`
already collects cracked/broken cell indices (`sim/terrain_ice_field.rs:95-104`) but
never drained them; a new `sim/ice_events.rs` drains both lists once per tick at the
end of `terrain_hazards::apply` and emits at the bundle's magnitudes and order.

- `src/audio/sfx.rs`: added `IceCrack` and `IceBreak` variants (lines 89-96, file 97 lines).
- `src/audio/catalog.rs`: mapped both to `Event::IceCrack` / `Event::IceBreak`
  (lines 128-129, file 132 lines).
- `src/sim/terrain_ice_field.rs`: added `pub fn take_events` using `std::mem::take`
  (lines 189-195, file 200 lines). Compressed the module doc by 5 lines to stay
  at the cap; the feasibility report's suggestion to relocate the trailing
  `mod tests` / `mod cells` lines to `sim/mod.rs` was not taken because those
  modules rely on `super::*` / `super::IceField` resolving against
  `terrain_ice_field`, and moving them would break those imports.
- `src/sim/terrain_hazards.rs`: one call `super::ice_events::tick(w)` at the end
  of `apply` (line 193, file 199 lines); compressed the module doc by 3 lines.
- `src/sim/ice_events.rs` (new, 31 lines): emits `IceCrack` at `cracked[0]`'s
  centre with size 2 when its hp is at or below 0.4 else 1, then `IceBreak` at
  the broken cells' centroid with size `min(3, n/4)`. Order matches `c3:6529-6560`.
- `src/sim/mod.rs`: declared `pub mod ice_events;` and the
  `ice_crack_sound_tests` test module (file 193 lines).

Flame cracks drain one tick later (`battle.rs:129` runs `terrain_hazards::apply`
before the flame pass at `:140`), an inaudible 60 Hz offset, recorded as accepted.

## 2. Bundle lines

- `c3:1348-1376`: `harm` pushes cracked/broken indices.
- `c3:6529-6538`: `IceCrack` from `cracked[0]`, magnitude `hp <= 0.4 ? 2 : 1`,
  then `cracked.length = 0`.
- `c3:6540-6560`: `IceBreak` at centroid `c/h, l/h`, magnitude `min(3, h/4)`,
  then `broken.length = 0`.
- `c3:7304-7305`: voice rows `ice-crack v(0.2,2,4)`, `ice-break v(0.4,2,8)`.
- `c3:7485-7488`: route arms `IceCrack` (1.2/0.9 vs 0.8/1.1) and `IceBreak`
  (`min(1.4, 0.8 + 0.2n)`, `R(n)`), already in `route.rs:234-241`.

## 3. Tests

New `src/sim/ice_crack_sound_tests.rs` (119 lines), 5 tests:

- `a_crack_above_the_gate_queues_one_ice_crack_at_magnitude_one`
- `a_crack_at_or_below_the_gate_queues_ice_crack_at_magnitude_two`
- `a_broken_cell_queues_one_ice_break_at_the_centroid`
- `a_no_harm_tick_queues_no_ice_sound`
- `a_repeat_tick_queues_no_ice_sound`

All pass. `audio/tests/coverage.rs` (257 lines, already over cap) gained
`Sfx::IceCrack` and `Sfx::IceBreak` in both lists (4 lines). `cargo test --lib
coverage` passes (12 tests).

## 4. Fail-on-old proof

Reverted only the emission (`super::ice_events::tick(w)` removed from
`apply`); checksum of `terrain_hazards.rs` before revert
`8a344470bc09014b9fbf3865b7410be00e90ecfed8f1ab18164889263731a481`, after
restore identical. Result:

```
test sim::ice_crack_sound_tests::a_crack_above_the_gate_queues_one_ice_crack_at_magnitude_one ... FAILED
test sim::ice_crack_sound_tests::a_broken_cell_queues_one_ice_break_at_the_centroid ... FAILED
test sim::ice_crack_sound_tests::a_crack_at_or_below_the_gate_queues_ice_crack_at_magnitude_two ... FAILED
... assertion `left == right` failed: crack queued 0 events
... assertion `left == right` failed: break queued 0 events
test result: FAILED. 2 passed; 3 failed
```

Restored production; all 5 tests pass again.

## 5. PARITY

Wording only in section 1 audit trail for rows 4, 52 and 80. No status, count or
bucket moves. Script check unchanged: 124 rows, 81 match / 36 differs / 1 missing /
6 invented; of the 37 differs-or-missing rows, 23 accepted divergence, 10 accepted
by the rule, 4 deliberate additions, Open none (buckets 23/10/4 = 37).

## 6. Line caps

- `src/audio/sfx.rs`: 97
- `src/audio/catalog.rs`: 132
- `src/sim/terrain_ice_field.rs`: 200
- `src/sim/terrain_hazards.rs`: 199
- `src/sim/mod.rs`: 193
- `src/sim/ice_events.rs`: 31
- `src/sim/ice_crack_sound_tests.rs`: 119
- `src/audio/tests/coverage.rs`: 257 (already over cap at HEAD, growth minimal)

## 7. Factual errors flagged

1. Brief lines 14 and 30 and feasibility report lines 11, 72, 92, 124 cite
   `04c888c` as the base. PR #186 has since merged to `main` as `971d88a`
   (HEAD here `b888a99`). Fail-on-old was run against the current pre-change
   tree instead, which is the operative old behaviour.
2. Feasibility report line 115 suggested relocating the trailing `mod tests` /
   `mod cells` lines from `terrain_ice_field.rs` to `mod.rs` to make room. That
   would break `super::*` and `super::IceField` resolution in those modules, so
   the module doc was compressed instead and the trailing mods stayed in place.
3. Feasibility report section 2 claims "Flame cracks are drained one tick later
   (`battle.rs:140` runs after `:129`)". Verified `battle.rs:129` calls
   `terrain_hazards::apply` and the flame pass runs later in the tick, so the
   ordering claim holds; recorded as accepted.

## 8. Files changed

- `src/audio/sfx.rs`
- `src/audio/catalog.rs`
- `src/sim/terrain_ice_field.rs`
- `src/sim/terrain_hazards.rs`
- `src/sim/ice_events.rs` (new)
- `src/sim/mod.rs`
- `src/sim/ice_crack_sound_tests.rs` (new)
- `src/audio/tests/coverage.rs`
- `PARITY.md`
- `docs/reports/2026-12-18-ice-crack-break-sound.md` (this file)

Full gate, digest check and CI watch left to the coordinator; not run here.