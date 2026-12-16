# 2026-12-16 — fix the pupil placement sign and authored rest pupil (F4 artifact)

## Why

The read-only resolution of sweep4's F4 watch item (`docs/reports/2026-12-16-chip-eye-dart.md`)
proved the Mythical chip's top-edge pupil is a port artifact, not the bundle: the bundle chip is a
baked static sprite whose pupil sits near-centred (measured +0.225 px down at 1x), while our chip
draws Giant live at `Motion::REST` (seed 0/time 0). The row-39 Y constant (`24634.6`) is correct;
the bug is that our authored rest pupil and `pupil_part` shift are both mirrored relative to the
shader: the shader places the pupil at eye-disc centre `+ look*GIANT_HEAD` (`c3:22213` shader
25137-25154, `sdCircle(e - look)`), ours draws it at `-look*GIANT_HEAD`. With the correct Y hash
the chip pupil sits 0.605 px above centre (top edge); with the sign fixed it sits 0.605 px below
centre (closer to the reference's +0.225 px down). The same sign error affects Giant battle eyes.

## What to do

1. `src/visuals/giant_eye.rs`: change `pupil_part` shift from `(REST_LOOK.0 - lx, REST_LOOK.1 - ly)
   * GIANT_HEAD` to `(lx - REST_LOOK.0, ly - REST_LOOK.1) * GIANT_HEAD` (`+dart*HEAD`), and correct
   the doc comment at `:97-98` to say the part carries the authored pupil by `+look*GIANT_HEAD` to
   match the shader placement. Keep `HASH_X 43758.5` and `HASH_Y 24634.6`; do not revert the hash.
2. `tools/geom/eyes.ts`: author the Giant `eye.pupil` at `[0.45, -2.3325]` (disc centre
   `[0.325, -2.37]` plus `REST_LOOK*GIANT_HEAD = (0.125, 0.0375)`), update the comment to say the
   pupil sits at `+look*GIANT_HEAD` from the disc centre, and regenerate
   `assets/data/unit-geometry.json` with `tools/geom/gen.ts` (use the repo's normal generator command;
   verify no unrelated geometry drifts).
3. Add the failing-today test from the report to `src/visuals/tests/giant_eye.rs`
   (`chip_rest_pupil_sits_where_the_bundle_draws_it`: drawn_y == `look.y*GIANT_HEAD` = +0.07397 body
   radii, > 0; today -0.07397). If any test pins the geometry hash or a snapshot pupil position,
   re-record it only with a 2026-12-16 dated attribution; never relax an assertion. Update
   `PARITY` row 35's geometry hash if the file hash changes, and row 39/89 text for the fixed sign
   and the chip's live-vs-baked sprite residual (0.38 px at 1x down vs reference) accurately;
   script-check counts (current 124 rows, match 81 / differs 36 / missing 1 / invented 6, buckets
   23/10/4 = 37; adjust honestly only if a status changes).
4. Photograph where bounded via the existing snap harness without a GUI launch:
   `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=palette-mythical`
   (and one Giant scene e.g. `giant-swing-overhead`), rebuild if stale, downscale 2560×1440 to
   1280×720, crop the Mythical chip eye and a Giant eye; judge at 1x that the chip pupil no longer
   sits against the top edge and is near-centred as the reference sprite; save crops under
   `docs/research/captures/2026-12-16/chip-eye-dart/`. Say plainly whether a still can attribute
   the Y destination (it cannot name the seed/time, but the position is measurable against the disc).

## Proof

- Fail-on-old: the new test fails on the current source (`drawn_y -0.07397` vs `+0.07397`); restore
  and pass. Geometry regeneration diff (only Giant pupil coordinates).
- Captures at 1x with the measured pupil offset from the disc centre before/after if feasible.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-chip-eye-dart-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Script-check PARITY counts after any row text/status edit.

## Rules

- Files you own: `tools/geom/eyes.ts`, `tools/geom/gen.ts` only if the generator needs a real fix,
  `assets/data/unit-geometry.json`, `src/visuals/giant_eye.rs`, `src/visuals/tests/giant_eye.rs`,
  tests that pin the geometry hash or pupil positions needing dated re-records, `PARITY.md` rows
  35/39/89 and matching summary/section text, the capture directory and report. Do **not** touch
  `src/ui/**`, `src/audio/**`, `src/sim/**` unrelated systems, `src/battle/terrain*`, other
  geometry defs.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read`
  not `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell
  with `sleep`.

## Report

`docs/reports/2026-12-16-chip-eye-dart-fix.md`: the two code/geometry changes, fail-on-old proof,
geometry diff, captures with 1x verdict and measured pupil offsets, re-recorded pins with
attribution, PARITY edits and scripted counts, gate lines.
