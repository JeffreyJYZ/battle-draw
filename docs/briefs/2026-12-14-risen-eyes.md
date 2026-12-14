# 2026-12-14 — a raised beast's eyes are milky, not sockets

## Why

The skeleton audit found one visible colour mismatch and one wrong number inside a row that said "exact":

- **Risen beast and Giant eyes.** The bundle's animal face branches use `undead ? vec3(0.95, 0.94, 0.77)
  : IVORY` for the eye disc and **omit the pupil when risen**; `skeletal` is only read inside `beanFace` and
  the cage branch. Our `eye_colour` (`visuals/skeleton.rs:44-53`, called from `draw.rs:145`) applies
  `SOCKET`/`NECRO_EYE` to `eye.disc`/`eye.pupil` on every skeletal brush, so a raised Boar gets a dark disc
  (3.16 px) and a purple pupil, and a raised Giant a dark disc of 7.36 px. That shows at unit scale.
- **The pinprick's base radius.** `skeleton.rs:103-125` reads `rr` from the eye white (0.21) where the shader uses
  the face `rr` (0.3): 0.51 px against 0.73 px. Sub-pixel, but the fractions are right and the base is not, which
  is why "exact" in row 84 was false.

## What to change

1. **Scope the socket colours to the brushes the bundle gives them.** `SOCKET`/`NECRO_EYE` belong to the
   `beanFace`/cage eyes (Skeleton, Necromancer, and whatever else the bundle's `skeletal` branch actually covers —
   read it, do not guess). Every other brush keeps its own face rule.
2. **Risen beasts and Giants get the milky eye and no pupil.** For a brush whose face is an animal face, when it is
   risen/undead, the disc is `vec3(0.95, 0.94, 0.77)` and there is no pupil drawn at all. A live Boar keeps its
   normal eyes.
3. **Pinprick base.** Feed the face radius (0.3), not the white's (0.21), into the existing fractions. Keep the
   fractions themselves.
4. Row 84 rewritten with the audit's text: the cage is a transcription, the pinprick fractions are right and the
   base was wrong, and the eye rule was applied to faces the shader never gives it.

## Proof

- A test per behaviour: a risen Boar's disc colour equals the milky constant and it emits **no pupil element**; a
  risen Giant likewise at its own radius; a Skeleton keeps `SOCKET` + `NECRO_EYE`; a live Boar keeps its live eye.
  Drive the production eye/draw path, not a copy of the colour table.
- A pin test that the pinprick's radius comes from 0.3, with the old 0.21 value failing.
- A 1× capture of whatever scene shows a raised beast or Giant. **If no scene does, say so** and add the smallest
  scene or fixture that shows it only if that is cheap; otherwise report the gap and prove the colours by element
  tree instead — a still that cannot show the thing proves nothing.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-risen-eyes-gate.log`; report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/visuals/skeleton.rs`, `src/visuals/draw.rs` (the eye call only), `tools/geom/eyes.ts` /
  `eye_accents.ts` only if the colour table lives there, `PARITY.md` row 84, and one test module. Do **not** touch
  `src/editor/**`, `src/battle/**`, `src/ui/**` or the terrain code.
- 200-line cap with tests counted. If regenerating geometry is required, regenerate once and prove it deterministic
  (two runs, one hash).
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-14-risen-eyes.md`: which brushes the bundle's socket rule covers, the colour and pupil change
with the lines, the pinprick base before/after, the tests, the capture verdict, and the rewritten row.
