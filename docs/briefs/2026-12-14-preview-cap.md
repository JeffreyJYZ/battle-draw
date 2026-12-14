# 2026-12-14 — the mine and barrel preview must be the size that lands

## Why

The terrain-preview audit found a real what-you-see-is-what-you-get defect, not just a mis-cited row: mines and
barrels are previewed through `visuals::draw_terrain` at `12r` / `6r` with **no cap**, while the field stamps them
through `terrain_stamps` capped at **9.45 px** and **9 px**.

- at the default width 14: a mine previews ~14 px and lands 9.45 px (1.48×); a barrel 14 against 9 (1.56×)
- at width 160: about 17× — the preview promises a stamp far larger than the one placed

The other terrain (wall, water, ice, tree, banana) reaches the same path with the same radius, so this is specific to
the two capped stamps. A player placing a mine by eye gets a smaller mine than the ring showed.

## What to change

1. Make the preview and the field share **one** size rule for every terrain kind, so the two cannot drift: the
   preview's mine/barrel radius must come from the same capped function the field uses, not from `12r`/`6r` directly.
   If the cleanest shape is a `terrain_stamp_radius(kind, width)` used by both, do that and delete the duplicate
   arithmetic.
2. Keep every other kind's current preview byte-identical in appearance — wall/water/ice/tree/banana already agree
   with their field stamps.
3. The audit's second point is **not** this lane's: the `0.5` floor that makes a brush-4 water stamp 20 px against an
   8 px stroke is shared by preview and field, so it is a divergence from the bundle, not a preview defect. Record it
   in row 101's text; do not change it.

## Proof

- A test that, for widths 4, 14 and 160, the preview radius equals the field stamp radius for **every** terrain kind —
  driven through the two production paths, not two copies of the formula.
- A 1× capture of the editor with a mine and a barrel selected at width 14 before/after, showing the ring now matches
  the placed stamp; state whether the difference is visible at 1280×720 (the audit says 1.48×, so it should be).
- Row 101 rewritten with the audit's text (the wall `0.75` lives in `pointer.rs:103-109`; spacing and sample step are
  our stamp approximation, not a bundle rule; the preview cap now matches), and `PARITY.md:177` and `:219` updated as
  the audit proposes.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-preview-cap-gate.log`; report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/editor/canvas.rs`, `src/editor/pointer.rs` only if the shared radius function belongs there,
  `PARITY.md` rows 101/177/219, and one test module. Do **not** touch `src/visuals/**`, `src/sim/**`, `src/ui/**`,
  `tools/geom/**` or the terrain modules' drawing.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-14-preview-cap.md`: the two radii before and after for mine and barrel at the three widths,
the shared function's shape, the test, the captures' verdict, and the row text.
