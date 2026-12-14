# 2026-12-14 — the bomb belongs in the hand, and the arm needs a shade

## Why

`docs/reports/2026-12-14-scale-at-1x.md` judged four parts at 1280×720 with a binary newer than the geometry.
Two passed — the skull's sockets and the katana's guard now read. Two failed, and neither failure is about size:

- **the Grenadier's bomb** grew from 0.38 to 0.55 radii and looks *identical* in the before/after crops, because
  it sits at face height (`[0.8, -0.795]`), where a dark disc reads as a nose. A held bomb belongs at hand
  height, forward and down;
- **the forearm** grew from `0.17 × 0.115` to `0.24 × 0.17` and is still a nub, because it is the body's own
  colour lying against the body. The accents table already distinguishes `MANE`, `FEET` and `SOCKET`; a limb
  needs the same treatment to read as separate.

## What to do

1. **Move the bomb** to hand height beside the body — the reference's `beanWeapon` 8 position if it can be read,
   otherwise forward and down from the shoulder so the silhouette shows a held object, not a face feature.
   Keep its radius around 0.5; size is not the lever.
2. **Give the forearm its own shade** in `tools/geom/accents.ts`, following how `MANE` and `FEET` are wired. It
   must stay darker or lighter than the body by enough to separate at 1× — state the delta you chose.
3. Do not touch the skull, the katana, the katana's guard or any brush's proportions beyond these two.

## Proof — and the rule that matters

- **Judge at 1×, never 3×.** A 3× crop is where all four of these parts looked convincing; it is not evidence.
- Capture `--snap-state=kit-field` and `--snap-state=bestiary` after a rebuild, confirm the binary's mtime is
  newer than `assets/data/unit-geometry.json`, then downscale to exactly 1280×720 before cropping, and read the
  bomb and the arm in those crops.
- A test that the bomb's painted centre sits below the body's mid-height and forward of its centre, so placement
  cannot drift back to the face.
- A test that the forearm's painted ink differs from the body's by a stated amount.
- Collateral: the changed set must be exactly the brushes that share the bomb op and `arm()` — name them and
  prove the rest are byte-identical, then re-record any pin that moved **using the real test helpers**, with the
  reason beside each.

## Rules

- Files you own: `tools/geom/shapes.ts`, `tools/geom/accents.ts`, the regenerated
  `assets/data/unit-geometry.json` (never hand-edited), and the pin files that must be re-recorded
  (`src/visuals/tests/kit_untouched.rs`, `sniper_prone.rs`, `standing_feet.rs`).
- **Run `cargo fmt`, then `cargo fmt --check`, before you finish** — five gates in two days died at that step.
- One gate, unpiped, to `/tmp/bd-bombarm-gate.log`. Report `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`, and
  never wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-bomb-and-arm.md`: where the bomb sits now, the arm's shade delta, both tests, the
collateral set, and the 1× crops with your own verdict — reads or does not.
