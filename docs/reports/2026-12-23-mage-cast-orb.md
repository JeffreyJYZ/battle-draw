# Mage cast sub-state and orb flare: verified, flare ported, cast blocked

Branch `fix/mage-cast-orb`, one tree, no worktree, cut from main after the `stampAt` PR
(`8424e7c`). This follows `docs/briefs/2026-12-23-mage-cast-orb.md` and the remaining Mage
blockers in `docs/reports/2026-12-23-mage-staff.md`. Every bundle line below was read in this
session from `docs/research/assets/c3e6031.pretty.js` (`c3`).

## Bundle facts verified

- **Mage init** (`c3:19184-19189`) seeds a four-slot `spellReady` row: `N` at
  `time + 2.2*rng.next()`, `P` at `time + 1 + 6*rng.next()*0.5`, `I` at
  `time + 2 + 9*rng.next()*0.5`, `H` at `time`. Its brain zeroes both goals and sets
  `face[i] = NaN` every tick, and a stunned Mage clears `subState` and returns (`:19191-19199`).
- **Cast selection**, after Engage and line of sight (`:19431-19433`):
  - `P` (lightning) when `spellReady[i*4 + P] <= time`, target within `260`, and at least
    three enemies within `60` (`:19434-19452`);
  - `I` (curse) when its clock is ready and a strongest enemy is within `240`
    (`:19453-19476`);
  - otherwise `N` (plasma) when its clock is ready (`:19478`).
- **`W`** (`:19481-19488`): `subState[i] = n + 1`, `timer[i] = time + z[n]`,
  `lastVictim[i] = e`, `aimX[i] = gen[e]`, goals cleared, with `z = [0.35, 0.55, 0.6]`
  (`:19140`). So `n` selects the spell and the stored sub-state is `n + 1`: 1 plasma,
  2 lightning, 3 curse.
- **Hold and release** (`:19258-19276`): while `subState > 0`, the Mage faces its victim when
  `isCurrent(lastVictim, aimX)`, and returns until `time >= timer`. Then `o = subState - 1`,
  `subState = 0`, and only if the victim is still current: `attack[i] = 1` and
  `spellReady[i*4 + o] = time + [2.2, 6, 9][o] * rng.range(0.8, 1.2)`.
- **Effects**: `N` spawns the plasma bolt (`:19277-19310`) aimed with `o = dist / C`
  (`C = 300`) at the target's predicted position, spawned at `shooter + dir*radius`, velocity
  `dir*C`, life `368/C`, damage `F.damage`, `plasma`, blast `G`. `P` is the lightning chain and
  pond shock (`:19311-19377`). `I` turns the victim into a Frog and leaves its group
  (`:19378-19408`).
- **Blink** (`:19225-19252`): a fleeing Mage with `spellReady[H] <= time` and
  `stateTime >= 2` teleports up to 320 px, then sets `spellReady[H] = time +
  10*rng.range(0.9, 1.1)` (`:19246-19247`).
- **Idle flourish** (`:14079-14096`): while Idle, with no nearest enemy and zero threat, a
  `0.3 * r.a` roll sets `subState = j`, `aimX = time`, `timer = time + 0.9*rng.range(0.6, 1.4)`;
  it holds goals at zero until the timer and then clears.
- **Raise and tint**: `St = clamp01(1 - (timer - now)/0.5)` while `subState > 0`
  (`:24092-24093`) is written `v_pose.w` (`:26292`), and the Mage's `more.w` is exactly
  `subState` (`:24223`).
- **Orb branch** (`:22213`, `shape == 21`): `raise = pose.w`, the staff turn is
  `-1.45 + 0.4*raise - pose.y*0.3`, and after the shaft:
  `spell = int(more.w + 0.5)`, the four `orb` colours, `o = w - vec2(1.9, 0)`,
  `flare = max(raise, pose.y)`, the glow `sdCircle(o, 0.48 + 0.1*sin(u_time*4))`,
  `if (flare > 0.05)` the star `sdStar5(rot(o, u_time*6), 0.4 + 0.4*flare, 0.5)`, the inked
  orb `sdCircle(o, 0.32)` and the white glint at `o + (0.09, 0.1)`, radius `0.1`.

### Factual checks on the brief and prior reports

- The brief's `:14079-14096`, `:19140`, `:19481-19488` and `:24092-24093` citations are all
  correct, and its `z = [0.35, 0.55, 0.6]` and `flare = max(raise, pose.y)` are exact.
- `docs/reports/2026-12-23-mage-staff.md` is right that `more.w` is the incoming-spell colour,
  but the source is the Mage's own `subState` (`:24223`), not the projectile: the tint changes
  during the wind-up, before anything is fired.
- That report's "the orb keeps its extracted palette colour" is now half true: the extracted
  orb accent is the no-spell tint `(0.55, 0.95, 1)`, so spell 0 matches it exactly; spells 1-3
  would retint the orb, which needs the unported sub-state.

## Production changes

- `src/visuals/mage_orb.rs` (new, 173 lines): the exact orb branch. `orb_center` is the staff
  turn applied to `(1.9, 0)` from `HAND + (0.25, 0)` (rest gives the extracted
  `(1.029, -2.6812)`); `flare` is `max(raise, attack)`; `star_radius` is `0.4 + 0.4*flare`;
  `star_points` is the exact ten-vertex `sdStar5` boundary; `orb_tint` carries the four
  colours. The draw paints the glow and star, then repaints the orb rim, the orb and the white
  glint, so the visible order is the branch's.
- `src/visuals/mood_marks_draw.rs` (154 lines): calls `mage_orb::draw(..., 0)` before the mood
  marks, because the weapon branch paints before `moodMarks` and `staff.orb` is the Mage's last
  layer. This keeps `src/visuals/draw.rs` at its 200-line cap.
- `src/visuals/mod.rs`: registers the module.
- `src/visuals/tests/mage_orb.rs` (new, 199) and `src/visuals/tests/mage_orb_tint.rs` (new, 55),
  registered in `src/visuals/tests/layers.rs`.
- `PARITY.md`: records the ported flare and the exact tint/cast blockers.

## Skipped: the cast and idle sub-state

Not ported, and no dead state was added. The exact blocker is the size of the machine, not a
missing formula:

- It needs a per-unit four-slot `spellReady` clock array seeded at spawn with three RNG draws
  (`:19186-19189`) plus per-spell cooldowns (`:19275-19276`), `H`'s blink clock (`:19246`).
- Three of its four effects have no port counterpart: the lightning chain and pond shock, and
  the Frog curse. `src/sim/defs_flags.rs:42` records that the Frog is not in this port, and
  neither `curse_type` nor a Mage spell clock exists (`rg -n 'spell_ready|spellReady' src`
  finds nothing; the Dragon's clocks are its own leap/kick fields,
  `src/sim/dragon.rs:74-77`).
- It keeps a `lastVictim` plus `aimX` generation check (`:19258-19264`), a `face = NaN`
  sentinel, and it holds the shared `subState`/`timer` across ticks (`:19481-19488`). This
  port's `state::entry_timer` rewrites `timer` on every state change, which
  `src/sim/giant_attack.rs:17-20` already documents as the reason a wind-up cannot live there.
- The Mage's current combat is the generic ranged path (`src/sim/attack.rs:68-70` calls
  `attack_fire::fire` with the JSON plasma block), so even the basic variant's aim (fixed
  `C = 300`, no spread or aim gate, `:19280-19299`) differs from `fire`'s lead and muzzle.
- Porting any part would add RNG draws and a 0.35-0.6 s hold, changing positions and damage
  timing and therefore the determinism golden, for a machine that would still lack three of
  its four spells. That is a broad AI/combat change with no exact end state.

## Tests

Raw foreground output, no filtering:

- `cargo test --lib mage_` 42 passed, 0 failed.
- `cargo test --lib visuals::tests::layers` 169 passed, 0 failed, 3 ignored.
- `cargo test --lib battle::field` 23 passed, 0 failed, 1 ignored.
- `cargo test --lib sim::snapshot` 9 passed, 0 failed.
- `cargo test --lib sim::determinism_tests` 1 passed: the golden digest is unchanged.
- `cargo test --lib attack_fire` 12 passed; `cargo test --lib sim::attack` 21 passed;
  `cargo test --lib projectile` 71 passed.
- `cargo fmt --check` clean; `cargo clippy --all-targets` finished with zero warnings.

## Fail-on-old evidence

The behavior change is the orb draw hook. `src/visuals/mood_marks_draw.rs` at HEAD:

```
7d5c2d60b41ce3ea8452e725ccb1485068384a07bdf158e0225c80ab999119f8  src/visuals/mood_marks_draw.rs
```

With the hook removed (that exact HEAD file restored), `cargo test --lib mage_orb`:

```
test result: FAILED. 6 passed; 3 failed; 0 ignored; 0 measured; 1918 filtered out
---- the_glow_is_always_drawn_and_swings_with_time ----
no glow at rest
---- the_star_shows_only_past_the_flare_threshold ----
no star at full attack
---- the_orb_and_glint_are_drawn_at_the_orb ----
the orb layer and its repaint: 1
```

With the hook restored, the file hashes back to
`ff7fcc32908ea14d085e3cd254da79f0921cc7e7e3dd2491019bb5a511296c2c` (byte-identical to the
before-run copy) and the same filter is 9 passed, 0 failed. The two tint tests pass in both runs
because they drive the painter directly; the three draw-level tests are what the hook supplies.

## Changed and new file hashes

```
ff7fcc32908ea14d085e3cd254da79f0921cc7e7e3dd2491019bb5a511296c2c  src/visuals/mood_marks_draw.rs
ef784790f628c06300d3a18007b6c54b9b8fe96f180c5f7a1c6663c003de1b02  src/visuals/mage_orb.rs
966b870cc227d02f2e742abc0056f57806aae8075f1c4faf5e9529f5093a36ab  src/visuals/tests/mage_orb.rs
ec9f6f4840c2e05cd5a88c71ea534d5083b882e81ed61112aada719978d166c7  src/visuals/tests/mage_orb_tint.rs
18e7776d15712078e6fd5cd0c7d1c5bd403ece911b29614406270553bb19f249  src/visuals/mod.rs
ac56299b4c2411c5362370ef05cdc36653f86c6ec9f02b74206b259b1049a3b3  src/visuals/tests/layers.rs
```

## `wc -l`

| File | Lines |
|---|---|
| `src/visuals/mage_orb.rs` (new) | 173 |
| `src/visuals/tests/mage_orb.rs` (new) | 199 |
| `src/visuals/tests/mage_orb_tint.rs` (new) | 55 |
| `src/visuals/mood_marks_draw.rs` | 154 |
| `src/visuals/mod.rs` | 165 |
| `src/visuals/tests/layers.rs` | 106 |
| `PARITY.md` | 309 |

## Remaining blockers

- The Mage cast/idle sub-state, and with it a live nonzero `raise` and the spell tints, stays
  unported for the reasons above. The flare is exact for the channels the sim has: `attack` is
  live, `raise` is exact whenever a sub-state exists, and `spell` is exact whenever `more.w`
  exists.
- The extracted orb ink is drawn outside its loop (one rim wider than the shader's inward rim),
  a pre-existing approximation recorded in `src/visuals/shade.rs:45-53`; the glow and star are
  painted over the orb and the orb is repainted, so no extra ink is left inside it.
- The full gate (`scripts/gate.sh`) was not run, per the brief, and is left to the coordinator.
