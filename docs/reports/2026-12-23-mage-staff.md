# Exact Mage staff pose: raise channel, pivot and transform

Branch `fix/mage-staff`, one tree, no worktree, cut from current main content after the
daze PR (`4622582`). This report follows `docs/briefs/2026-12-23-mage-staff.md` and
`docs/reports/2026-12-23-visual-gaps.md` item 3. Every bundle line below was read again in
this session from `docs/research/assets/c3e6031.pretty.js` (`c3`), never copied from an
earlier report.

## Bundle facts verified

- The Mage's weapon is the shape-21 branch of the unit shader (`c3:22213`), gated
  `} else if (shape == 21) {` with no `undead` condition. Its full text:
  `float raise = pose.w; vec2 w = rot(g - HAND - vec2(0.25, 0.0), -1.45 + 0.4 * raise - pose.y * 0.3);`
  then `sdSegment(w, vec2(-0.8, 0.0), vec2(1.6, 0.0)) - 0.12` for the shaft and the orb at
  `o = w - vec2(1.9, 0.0)`. `HAND` is `vec2(0.55, -0.795)` (`c3:22213`).
- `raise` is `pose.w`, the signature channel, and it is read as `pose.w`, not `held.w`.
  `held` is `pose` with `held.x += WEAPON_LAG * sway + WEAPON_BOB * sin(2*walk.x) * min(walk.y, 1)`
  (`c3:22213`), and the Mage branch has no `held.x` term, so the held-weapon lean is
  suppressed for it. The brief's "no `held.x` lean" is correct.
- The signature channel is written for every unit row: `Y[he + 11] = z.signature`
  (`c3:26292`), into `v_pose.w`. `St` starts at 0 (`c3:24056`) and the Mage branch is
  `u.subState[i] > 0 && (St = V(1 - (u.timer[i] - w) / 0.5))` (`c3:24092-24093`), with
  `V = (t) => (t < 0 ? 0 : t > 1 ? 1 : t)` (`c3:23763`). So `raise = clamp01(1 - (timer - now) / 0.5)`
  while the Mage's cast sub-state runs, else 0. Range 0..1.
- That sub-state is the cast wind-up: `u.subState[i] = n + 1` and
  `u.timer[i] = t.time + z[n]` with `z = [0.35, 0.55, 0.6]` (`c3:19140`, `:19483-19484`).
  The same `timer` formula also reads the generic idle flourish (`c3:14079-14096`), which sets
  `subState = j` and a `0.9 * rng.range(0.6, 1.4)` timer.
- The extracted Mage geometry is the branch at rest. The note in
  `assets/data/unit-geometry.json:109885` says "The staff and orb are beanWeapon shape 21
  raised at rest (rot -1.45 about HAND+(0.25,0))", and the numbers check out: the shader's
  shaft endpoints at rest are `HAND + (0.25, 0) + rot((-0.8, 0), 1.45) =
  (0.7036, -0.0008)` and `(0.9928, -2.3833)`, exactly the extracted staff segment, and the
  orb `(1.029, -2.6812)` is exactly `pivot + rot((1.9, 0), 1.45)`.

### Factual corrections

- The brief's "two-turn transform" and "if current `Part` only supports one turn, add the
  bounded capability" does not apply. The rest turn and the live turn share the same pivot
  `HAND + (0.25, 0)`, so `rot(delta, p) after rot(-1.45, p)` is one turn by
  `-1.45 + delta` about `p`. Since the geometry already carries `-1.45`, the live transform is
  a single turn by `delta = 0.4 * raise - 0.3 * attack`. No second turn was added.
- `docs/reports/2026-12-23-visual-gaps.md:303` said the exact transform "stays blocked"
  because raise is unpublished. The transform is now exact and the raise channel is
  published; what remains unported is the Mage's cast and idle sub-state that drives it.
- `docs/reports/2026-12-23-visual-gaps.md:86-88` said `SnapMotion` publishes signature "only as
  the Giant's `giant_windup`". That is true of the port before this change; in the bundle
  `v_pose.w` is written for every unit and each brush has its own `St` branch. The Giant's
  field keeps its own meaning and is unchanged.

## Production changes

- `src/visuals/motion.rs`: new generic `Motion::raise`, documented as `v_pose.w`
  (`SnapMotion::raise`), and `raise: 0.0` in `Motion::REST`. `giant_windup` is untouched.
- `src/visuals/motion_from.rs`: maps `s.raise` into `Motion::raise`.
- `src/visuals/attack_pose.rs`: `BRUSH_MAGE = 18`, `MAGE_STAFF_PIVOT = HAND + (0.25, 0) =
  [0.8, -0.795]`, `MAGE_STAFF_RAISE = 0.4`, `MAGE_STAFF_ATTACK = 0.3`, and a `"staff" |
  "staff.orb"` arm guarded by the Mage brush that returns
  `Part { turn: Some((MAGE_STAFF_PIVOT, 0.4 * raise - 0.3 * attack)), ..Part::STILL }`.
  The Necromancer's own `staff` tag is not affected, and the held-weapon lean is replaced
  for this branch only.
- `src/sim/snapshot_motion.rs`: new `SnapMotion::raise` and `MAGE_RAISE_SPAN = 0.5`, plus
  `mage_raise(def, sub_state, timer, now)` implementing the bundle's Mage `St` exactly.
- `src/sim/snapshot_rebuild.rs`: publishes
  `raise: mage_raise(u.def, u.sub_state, u.timer, w.time)`.
- `src/battle/field_bench.rs`: the full `SnapMotion` literal carries a varying `raise`.
- `src/sim/snapshot.rs`: registers `snapshot_raise_tests`.
- `PARITY.md`: records the exact transform, the published channel and what remains unported.

## Tests

- `src/visuals/tests/mage_staff.rs` (new, registered in `visuals/tests/layers.rs`):
  - `the_mage_staff_turns_about_hand_plus_a_quarter_by_the_attack`: staff and orb at
    attack 0.5 have pivot `[0.8, -0.795]` and angle `-0.15`.
  - `the_mage_staff_raise_adds_four_tenths_and_the_attack_takes_three`: at raise 0.75 and
    attack 0.5 the angle is `0.15`; raise-only is `0.4` and attack-only `-0.3`.
  - `the_mage_staff_does_not_take_the_held_weapon_lean`: sway 1, stride 1, phase 1 leaves the
    angle 0.
  - `the_mage_staff_at_rest_is_the_identity_turn`.
  - `the_raise_moves_no_other_weapon`: rifle, spear, bow, lance and katana parts are equal
    with raise 0 and raise 1.
  - `the_raise_turns_the_drawn_staff_and_leaves_the_body`: a real draw's flat fills change
    while the body's gradient fills are identical.
- `src/sim/snapshot_raise_tests.rs` (new, registered in `sim/snapshot.rs`):
  - `the_mage_raise_ramps_over_the_last_half_second_of_its_cast`: timer offsets 0.35, 0.55,
    0.6, 0.25 and 0 give 0.3, 0, 0, 0.5 and 1; a past timer clamps at 1.
  - `no_cast_and_no_other_brush_publish_a_raise`: sub-state 0 or a Soldier/Necromancer gives 0.

## Fail-on-old evidence

Run sequentially, old files restored from `HEAD` and checked byte for byte.

Original files, `sha256` before any change:

```
ad4d807edd1782057d9ced11b30c6c907df1ec8d41e177cf9d55c06894c6d346  src/visuals/motion.rs
5770bf20c6079e4aedcb444f39bc9a6b3316e46c843705ae5413dac28142a94f  src/visuals/motion_from.rs
0e2a8c50870161d967df06c006c61ed2aa3ca709d8551a6db54d1112c02594b8  src/visuals/attack_pose.rs
e363a5eb6a9541c1d81e15dbe454c99e189c046ece0c7e8769f457a8892d300d  src/sim/snapshot_motion.rs
bbaaf9a9618d5138eadc60a2cb0b7f262f8757566d00608438bf7df7f0c34043  src/sim/snapshot_rebuild.rs
6f6e162df67ea9f1e9a39522221e85ed6ed0d22f922f3d1c244a7a45ddbc82e9  src/battle/field_bench.rs
```

Changed files, `sha256` after the change (and again after the old-code run was restored back):

```
fa51301b7e8ac9e6f642dea7c5475840b6551d6e2813c2bd0b244c1417bd9ded  src/visuals/motion.rs
7f6d34859685a70281dd3fa4f74bf87ca705be050ad570e110d677b7380df7bb  src/visuals/motion_from.rs
5e793bfbb1af2e5fc793cd62503191000b65cffdc373b7cd141edef20308abbf  src/visuals/attack_pose.rs
08f7364feeba9a013faf806291ec9f40b1dc4e4ebf35db34bb175791a39ee6d0  src/sim/snapshot_motion.rs
7d24fc359a8906cf76bb2492653d7dc3b8086bdecf73b5c77bf8cf5c0495f2f4  src/sim/snapshot_rebuild.rs
9468e7802e4e075155f23fc693dad09214820a2e60d3605929156cc5ba75573e  src/battle/field_bench.rs
```

The restored old files reproduced the first table exactly, and copying the new files back
reproduced the second table exactly.

Staff pivot and lean, red on the old source with the new test compiling against it:

```
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1905 filtered out
staff: pivot [0.55, -0.795], want [0.8, -0.795]
lean 0.3454649, want 0: the branch reads no held.x
rest pivot [0.55, -0.795]
```

Raise channel, red on the old source. This is a compile red because the field and helper are
the new API the test names; the behavioural values are pinned by the green run after it:

```
error[E0609]: no field `raise` on type `SnapMotion`
  --> src/sim/snapshot_raise_tests.rs:21:17
error[E0560]: struct `visuals::motion::Motion` has no field named `raise`
  --> src/visuals/tests/mage_staff.rs:55:9
error: could not compile `battle-draw` (lib test) due to 5 previous errors
```

## Targeted runs

Raw output, no filtering, executed in the foreground:

- `cargo test --lib visuals::tests::layers`: 160 passed, 0 failed, 3 ignored.
- `cargo test --lib visuals::tests::layers::motion`: 6 passed.
- `cargo test --lib visuals::tests::layers::attack_pose`: 11 passed.
- `cargo test --lib battle::field`: 22 passed, 0 failed, 1 ignored.
- `cargo test --lib sim::snapshot`: 9 passed.
- `cargo test --lib sim::determinism_tests`: 1 passed, golden digest unchanged.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: finished with zero warnings.

The full gate (`scripts/gate.sh`) was not run, per the brief, and is left to the coordinator.
The change is snapshot/render-only, and the determinism golden is unchanged.

## Changed files, exact `wc -l`

| File | Lines |
|---|---|
| `src/visuals/tests/mage_staff.rs` (new) | 149 |
| `src/sim/snapshot_raise_tests.rs` (new) | 45 |
| `src/visuals/motion.rs` | 200 |
| `src/visuals/motion_from.rs` | 56 |
| `src/visuals/attack_pose.rs` | 141 |
| `src/sim/snapshot_motion.rs` | 163 |
| `src/sim/snapshot_rebuild.rs` | 200 |
| `src/battle/field_bench.rs` | 175 |
| `src/sim/snapshot.rs` | 192 |
| `src/visuals/tests/layers.rs` | 102 |
| `PARITY.md` | 307 |

Every file is at or under the 200-line cap. `motion.rs` stays at 200 by joining one blank line
between two constant docs, with no content removed.

## Remaining blockers

- The Mage's cast and idle sub-state is not simulated in this port: no `spellReady` cast
  clocks and no 0.9 s idle flourish (`c3:14079-14096`, `:19140`, `:19483-19484`). `raise`
  therefore reads 0 in live play today, and the staff shows only the `-0.3 * attack` kick.
  The channel and transform are exact for whatever sub-state the sim provides, so porting
  that state later needs no visual change.
- The orb's spell-colour flare star (`c3:22213`, `flare = max(raise, pose.y)`) is extra ink
  and is not drawn; the orb keeps its extracted palette colour, while the bundle tints it by
  the incoming spell (`more.w`).
- The daze body-rotation term recorded in the visual-gaps report is unrelated and untouched.
