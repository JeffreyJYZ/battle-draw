# 2026-12-16 — rows 31-57 visuals/chrome fixes

Work on `fix/specials-bundle` at `792037b`. Tree at start: three untracked audit/brief files from the
read-only lane; no source edits of another lane were present in the files owned here. No commits, no
pushes, no GUI launch, no capture taken (captures are user opt-in in this repo and `tools/capture.sh`
launches the app, which the brief ruled out).

Bundle notation: `c3` is `docs/research/assets/c3e6031.pretty.js`. The eye-dart and wall-face
constants live in the unit shader string at `c3:22213` and `c3:22228`; the audit's "shader lines
2714-2721" and "line 154" are positions in those expanded strings, not `c3` file lines.

## 1. Row 39 — Giant eye Y hash

**Before.** `visuals/giant_eye.rs:48-50` defined one `hash(v) = fract(sin(v)*43758.5)` and used it
for both axes at `:62-69`. The shader's `from`/`to` use `43758.5` for X and `24634.6` for Y.

**After.** `HASH_X = 43758.5`, `HASH_Y = 24634.6` are named constants; `hash_x` and `hash_y` are
separate functions and `eye_dart` uses them on the matching axes. `visuals/tests/giant_eye.rs`
recomputes both axes from the bundle constants and compares at six seeded times, and a third test
asserts the two Y sequences differ by >0.01 at one sample so the test cannot pass on the old code.

**Fail-on-old, numeric.** `git show HEAD:src/visuals/giant_eye.rs` shows the single `hash()` at
line 48 and its four uses at 63-68. Recomputing the Y axis with each multiplier:

| seed, time | old (43758.5) | bundle (24634.6) | difference |
|---|---|---|---|
| 0, 0 | -0.060957 | 0.029176 | 0.090134 |
| 1.3, 0.8 | 0.007143 | -0.051418 | 0.058561 |
| 2.6, 1.7 | 0.032442 | -0.045051 | 0.077494 |
| 7.9, 8.1 | -0.008725 | 0.075500 | 0.084224 |

Worst of the six samples: 0.090134 face units of Y, i.e. `0.090134 * EYE_DART_Y(0.16) *
GIANT_HEAD(1.25) * radius`, about 2.3 px at radius 8.63 and 5.4 px at the Giant's own 19. All
three new tests fail on the old source and pass now.

## 2. Row 44 — falling corpse meat factor and raised gate

**Before.** `body::fade(age)` was only `(1 - max(0,(age-0.75)/0.35))`. `Pops` had no meat field,
`spawn::deaths` emitted a body for every dead unit, and `sim::corpse::Corpse` carried a boolean
`eaten` only. The bundle's `(0.3+0.7*H)` and its `0 === d.raised[s]` gate were absent.

**After.**
- `sim/corpse.rs`: `Corpse.meat: f32` (remaining fraction, 1 for a fresh body) plus
  `meat_fraction()`, which reads 0 once the body is eaten or gone. `Default` is explicit so the
  field cannot silently revert to the derived `0.0`.
- `sim/colony_carry.rs`: `remaining_meat(banked, worth) = clamp(1 - banked/worth, 0, 1)`, used in
  `bank` with the corpse's whole `worth(mass, burning)` (`:164-170`). A full bank gives H=0.
- `battle/effects/kinds.rs`: `Pop.meat` and `Pop.corpse: Option<usize>`; `pool.rs` adds
  `spawn_death` and `iter_mut` while `spawn` keeps its old signature as a fresh-body wrapper.
- `battle/effects/body.rs`: `fade(age, meat)` multiplies the hold factor by
  `MEAT_FLOOR 0.3 + MEAT_SCALE 0.7 * H` (`c3:27634-27636`).
- `battle/effects/state.rs`: refreshes each live pop's meat from its sim corpse every frame, so a
  body that is banked during its 1.1 s window dims in the same frame.
- `battle/effects/spawn.rs`: skips the pop entirely when `u.corpse.raised` (`c3:27206`); the bundle
  puts body and ghost behind the same gate, so both are suppressed.

**Tests.** `body_tests.rs` pins H=0 and H=0.5 against the product at age 0.9 and checks the window
is unchanged; `colony_carry_tests.rs` pins remaining_meat at 0/0.5/1 and the bank writing H=0;
`corpse_tests.rs` drives the production `Effects::update` to prove a raised slot paints no pop and
a death publishes then refreshes 0.5 -> 0.0.

**Fail-on-old, numeric.** `git show HEAD:src/battle/effects/body.rs:162-163` is the timing-only
fade. At age 0.9 the old alpha is 0.571429; with H=0.5 the bundle is 0.371429 and with H=0 it is
0.171429, gaps of 0.20 and 0.40. `git show HEAD:src/battle/effects/spawn.rs:117-122` sets
`was_alive` false and calls `pops.spawn` with no `corpse.raised` check, so the raised-slot test
would have found one pop instead of zero.

**Honest limit.** Our sim banks a whole corpse in one step, so a live scene shows H=1 or H=0; the
bundle's per-bite descent through 0.5 is exercised by the formula test, not by a live haul. PARITY
row 44 records this rather than claiming a per-bite ramp.

## 3. Row 55 — wall face ramp

**Before.** `terrain_wall.rs:86-118` filled the face with one flat `WALL_FILL * FACE_DARK` colour;
`FOOT_DARK 0.82`, `WALL_HEIGHT 7` and `STONE_TONE 0.05` were constants in the bundle only.

**After.** `face_colour(depth, block)` transcribes the shader line:
`u_fill * FACE_DARK * mix(1, FOOT_DARK, depth/WALL_HEIGHT) * (1 + STONE_TONE*(block*2-1))`.
The face is now filled by a new `visuals::draw_terrain_cut_gradient`, with a vertical
`Gradient::linear` whose endpoints are pinned to `ridge_y` and `ridge_y + WALL_FACE_PX`, the visible
strip, so the ramp is not spread over the mask's full height under the top fill. Chips and the
tapered ends remain folded into the same even-odd path.

Numbers at `WALL_FILL = (102,100,98)/255` and `FACE_DARK 0.68`: head
`(0.2720, 0.2667, 0.2613)`, foot `(0.2230, 0.2187, 0.2143)`, a drop of about 12.5 eight-bit
levels on the drawn face (the audit's ~18 levels was measured against the undarkened 0.4 fill).
Mid-depth is the exact arithmetic mean. A block roll of 0 or 1 moves the head tone by ±3.5 levels.

**Fail-on-old.** `git show HEAD:src/battle/terrain_wall.rs:86,109-117` shows the flat face tuple and
`draw_terrain_cut(..., rgba(face), &face_bites)` with no gradient op. The new
`terrain_wall_ramp_tests.rs` test scans the drawn shape for `Op::FillCompoundGradient` and asserts
its two stops are the head and foot tones, so it fails on the old flat fill. The value test pins
head, mid, foot and both `STONE_TONE` ends.

**Residual, accepted by the rule.** The ±`STONE_TONE 0.05` per-block variation is expressed and
tested in `face_colour` but drawn at the neutral block `0.5`: it would add roughly 7 eight-bit
levels of spread across a block pair, under the player-visible threshold at 1x, and the repo has
no per-block clipping primitive. The two other differences are deliberate and dated: `WALL_FACE_PX
7 -> 10` (`2026-12-13-terrain-stamps.md:23`, `2026-12-13-wall-ground.md:13`) and `FLAG_JOINT 0.92 ->
0.8` (`2026-12-13-terrain-stamps.md:27`). Both keep their pins; none was relaxed. Row 55 moves from
`match` to `differs`, bucket `accepted by the rule`.

**Existing tests adapted to the new primitive (no relaxation).** Five pre-existing tests counted
the face as one flat `FillCompound` op, so the gradient op made them report two fills instead of
three: `terrain_layer_tests.rs:22-33`, `terrain_layer_footprint_tests.rs:86-105`,
`terrain_wall_ground_tests.rs:33-52`, and the contour counter in
`terrain_wall_tests.rs:a_damaged_wall_shows_chips`. Each now also accepts
`Op::FillCompoundGradient` as the same face, taking its head stop as the representative colour.
The op count (3), the contour count (3 for the intact top), the footprint extents, the ground-line
foot bbox and the luminance ordering are asserted exactly as before.

**File split for the 200-line cap.** `terrain_wall.rs` was 217 lines after the ramp; the stone
overlays moved to `terrain_wall_stone.rs`, the end taper to `terrain_wall_taper.rs`, and the two new
ramp tests to `terrain_wall_ramp_tests.rs`. `terrain_wall.rs` is now 182 lines, no comment or test
removed. The five adapted test files stay under the same cap.

## 4. Row 53 — Sniper perch pose and citation

**Before.** PARITY cited `c3:17806-17811` (the Ape brain) and claimed "climb and hang pose 5".
`sim/stance_perch.rs:39-46` already had the right Sniper spec (anchor offset 0, climb 1.1 s,
release 100) and `sim/pose.rs:91-92` already assigned pose 5 to the Ape and pose 4 to the Sniper,
so this was a record error, not a behaviour gap.

**After.** Row 53 cites `c3:20515-20641` for the Sniper anchor and names `c3:17806-17823` as the
Ape brain; the delta states pose 4 prone for the Sniper and Ape-only pose 5 hang. `pose_tests.rs`
now pins the numeric ids (`POSE_HANG == 5`, `POSE_PRONE == 4`) and the driven Ape/Sniper states,
so a swapped mapping fails.

## 5. Row 51 — honest caveat

Row 51 previously said "battle/view.rs asserts it". The test at `battle/view.rs:263-278` checks that
a fresh battle paints no debris; there is no field-offset assertion and no shake or frost code.
The row now says exactly that and keeps `match`, with the bundle's only `shake` named as the
archer's 0.025 weapon vibration (`c3:22213` expanded line 1088), not a field offset.

## 6. Row 35 and stale citations

Row 35's keep set now cites `sim/raise_defs.rs:18-42` (re-exported at `defs_table.rs:79`) instead of
`defs_table.rs:70-85`, `visuals/undead.ts:99-120` instead of `:38-120`, and the committed geometry
hash is `3055eadb87a5...` (was `483e0b42...` before the katana landings). The accepted-divergence
text is otherwise unchanged. Other citation fixes: rows 32, 33, 41, 42, 43, 46, 47, 48, 50, 54.

## 7. Counts, scripted

Correction: my first count script matched only plain numeric ids and missed the three sub-rows
`80a` (match), `80b` (differs, accepted divergence) and `80c` (differs, accepted divergence). A
corrected script matching `[0-9]+[a-z]?` on the current tree printed:

```
rows 124 statuses {"match":86,"differs":31,"invented":6,"missing":1}
buckets 32 {"accepted divergence":18,"accepted by the rule":10,"deliberate additions":4}
subrows 80a:match 80b:differs 80c:differs
row55 differs | accepted by the rule
```

So 124 rows = 121 numeric ids plus `80a`/`80b`/`80c`, and 32 bucket entries = differs 31 + missing
1. The brief's 124 / 86 / 31 and 18/10/4 was right. The wave's own delta is exactly match -1,
differs +1, accepted-by-the-rule +1 (row 55 only). PARITY.md's section 1, section 9 and this report
carry the corrected numbers; no row status was changed by the correction.

## 8. Captures, deferred items and gate

No capture was taken: no snap state can attribute a Giant's Y dart, and capture is user opt-in in
this repo. `terrain-field` does show a wall but no still was authorised. Deferred items (STONE_TONE
geometry, live H 1/0 only, row 51's debris-only guard) carry line numbers in the companion report.
Final `scripts/gate.sh`: **GATE_EXIT=0**, 1513 + 48 + 0 tests passing, 0 failed; the first gate run
was 101 on five flat-face op assertions, adapted and re-run green. Full numbers, every `test result:`
line and the capture/deferred detail are in
`docs/reports/2026-12-16-visuals-fixes-evidence.md`.
