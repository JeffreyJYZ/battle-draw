# 2026-12-13 — the four transcribed brushes on the field

## What was added

A sibling scene, `kit-field`, rather than four more lanes in `bestiary`. The bestiary fields
five unit brushes; adding Grenadier, Ninja, Mage and Necromancer makes nine rows in the merged
counts panel, which folds at seven (`MAX_ROWS` in `src/battle/hud/row.rs`), so two brushes
would be hidden behind `+2 more` instead of shown. The sibling fields exactly the four new
brushes, so the panel carries four rows and every row is listed.

- Lane: `scene_kit_field` in `src/demo.rs`, registered as `SnapState::KitField` (`kit-field`)
  in `src/demo.rs` and as the `kit-field` Rune scene in `src/main.rs`. No drawing code changed.
- Brushes per side: Grenadier (4) at lane y 170, Ninja (7) at y 275, Mage (18) at y 380,
  Necromancer (21) at y 485 (logical, canvas 1280x720). Each lane is a 40-point stroke at the
  demo width of 12, which stamps three units a side at these brushes' spacing (21.12, 21, 22,
  22). The right side is drawn right-to-left, toward the midline, so its stamps face the enemy.
- Seeded and repeatable: `AppState::headless()`, the battle ticked, then paused. Ticked two
  seconds, not the bestiary's three: at three seconds the test failed on Ninja facing, and the
  positions showed why. The left Ninjas were at x 620-637 with two of three facing back west,
  meaning the pairs had met at the midline and were brawling and turning. At two seconds every
  brush is still advancing in its own lane, out of contact.
- Counts panel at capture: 6 Grenadier, 6 Ninja, 6 Mage, 6 Necromancer (three a side each),
  four rows, all listed, clear of the lowest lane.

## Test

`kit_field_scene_fields_the_four_kit_brushes_on_both_sides` in `src/demo_tests.rs` drives the
real scene builder through `snap_state(SnapState::KitField)` and asserts:

- `kit-field` parses to `SnapState::KitField`, the scene is paused, ticked, and not done;
- for each of Grenadier, Ninja, Mage and Necromancer, at least two living units stand on each
  side of the midline, and every living unit of the brush faces the enemy (right on the left
  side, left on the right side);
- the laid-out view contains the keys `paused`, `counts`, `count-4`, `count-7`, `count-18`
  and `count-21`.

This test passed once individually before the gate (1 passed).

## Capture

Binary check before capturing: `target/debug/battle-draw` rebuilt at 21:14:38 SGT, newer than
`src/demo.rs`, `src/main.rs` and `src/demo_tests.rs`, and a zsh glob over `src/**/*.rs` found
0 sources newer than the binary at capture start. A concurrent lane was editing
`src/battle/terrain_wall*` in the same tree during this pass; the kit-field scene draws no
wall, so its verdicts below are unaffected, and every capture was taken from the rebuilt binary.

- `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/kit-field.png --settle --snap-state=kit-field`
  (2560x1440, 46041 instances).
- Crops in `docs/research/captures/2026-12-13/crops/kit-field/`, each a 2x upscale of the
  stated rectangle in the original 2560x1440 capture:
  `grenadier-left.png` (300, 200, 700x320), `grenadier-right.png` (1600, 200, 700x320),
  `ninja-left.png` (650, 450, 700x320), `ninja-right.png` (1350, 450, 700x320),
  `mage-left.png` (340, 570, 700x360), `mage-right.png` (1700, 570, 700x360),
  `necromancer-left.png` (0, 790, 540x360), `necromancer-right.png` (2030, 790, 530x360).

## Verdict per part

### Grenadier's bomb: reads, held. Fuse does not.

The black round bomb overlaps the front of the body at chest-to-cheek height on all six units,
mirrored correctly (front-right on the left side, front-left on the right). It is not detached
and not hidden: it covers the lower front of the body and both eyes stay visible above it. At
roughly a third of the body width it is plausible held ordnance, not a wrong scale. The weak
part is the fuse: a short tan dash angled down and forward below the bomb, which reads as a
small stick or handle rather than a fuse, with no curl or spark visible at field scale. No hand
or arm is visible; the hold reads by overlap with the body front alone.

### Ninja's katana: reads in the crop, marginal on the field.

The blade is a thin grey line leaving the body at lower-cheek height and pointing forward and
up at about 45 degrees, mirrored correctly on the right side, with the red headband tails
trailing behind. It is drawn, not detached and not hidden behind the body, and its length
(about half the body height) is plausible. Two defects: the blade grows out of the cheek line
with no visible arm, hand, grip or guard separating it from the face, the same seat as the
soldier rifle defect recorded in the field pass; and at native full-field scale the blade is
one to two pixels wide, so it is the first of the four parts to disappear at a glance. Clear in
the 2x crops, near-invisible in the full frame.

### Mage's staff and orb: reads best of the four.

The tan staff stands vertical at the front edge of the body, foot on the ground beside the
feet, shaft overlapping the hat brim and robe, capped by a pale blue orb that clears the brim.
Mirrored correctly on both sides. It is planted and held at once, not floating and not detached,
and the orb sits on the shaft end rather than beside it. The staff is taller than the body
(about one and a half times), which is the right wizard-staff scale. The face is hidden behind
the hat on every Mage, which predates this kit; the staff itself covers only the body's front
edge.

### Necromancer's skull staff: staff reads, skull does not read as a skull.

The dark staff stands vertical at the front edge, foot at the ground, white skull raised on its
top beside the hood, on both sides, mirrored correctly. Nothing is detached or hidden behind
the body. The skull is the failure: at field and crop scale it is a featureless white egg, a
match-head or cotton bud on a stick, with no eye socket or jaw cue, so it reads as a plain knob
rather than a skull. The staff also crosses the front eye of the nearest unit in each cluster.
The Necromancer cluster is more crowded than the other three because the Necromancers idle at
their stamps with no corpse to raise, so the three bodies overlap each other where the movers
have spread into their lanes.

## Gate

One gate run, unpiped, to a file, as briefed:
`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-kitfields-gate.log 2>&1`

- `GATE_EXIT=101`
- Every `test result:` line in the log (one):
  `test result: FAILED. 1317 passed; 1 failed; 17 ignored; 0 measured; 0 filtered out; finished in 100.38s`

`cargo fmt --check` and `cargo clippy` passed (the gate reached `cargo test`); the release
build did not run because the gate stops at the failing test stage. The kit test itself passed
inside the gate (`kit_field_scene_fields_the_four_kit_brushes_on_both_sides ... ok`), as did the
existing bestiary test.

The single failure is not in a file this lane owns:
`battle::terrain_wall::tests::a_damaged_wall_shows_chips` panicked at
`src/battle/terrain_wall_tests.rs:142` with `left: 3, right: 1` ("an intact wall's top is its
mask alone"). That is a race with the concurrent terrain lane sharing this tree. The gate reused
the test profile compiled by this lane's earlier targeted test run (`Finished test profile in
0.46s` in the log), so it ran the previous version of that test, which expected 1 contour. The
terrain lane edited its test file at 21:16:20 SGT, during the gate, to expect 3 contours (mask
plus its two end cuts, the behaviour its code now draws). No second gate was run, per the brief's
one-gate rule; the merged tree needs its own gate round once the terrain lane lands.
