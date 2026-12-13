# 2026-12-13 — transcribe the kit the geometry never had

## Why

`docs/reports/2026-12-13-silhouette-audit.md` settles what the palette review only suspected: most of
the missing pieces are **transcription gaps**, not chip styling. The reference's shader draws kit that
our transcribed SDF never copied, so the parts are missing on the field as well as in the chip:

| brush | what is missing | where it lives in the reference |
|---|---|---|
| Grenadier | the held bomb | `beanWeapon` shape 8 |
| Ninja | the katana | `beanWeapon` shape 46 |
| Mage | staff and orb | `beanWeapon` shape 21 |
| Zombie | the forward arms | `zombieArm`, drawn in every living state |
| Cavalry | the rider (the `kit` list names `rider` but no op or layer exists) | rider at scale 0.46 about `(-0.18, -2.2)` with shape-19 headgear, lance raised from the hand |
| Necromancer | staff/skull placement: present but at the waist | shader puts the skull raised beside the hood, about two radii higher |

Two are **not** this lane: Dragon's folded wing is an art gap with the geometry already present but
gated off (`src/visuals/dragon.rs:108,125`) — that is its own smaller job; and the accepted divergences
(Dragon horns, Snake neck raise, Giant club, Alligator profile, Barrel diamond) are recorded, not fixed.

## What to do

1. Transcribe each missing `beanWeapon` branch into `tools/geom/shapes.ts` as it is in the reference,
   with the same rotation, scale and anchor. Regenerate `assets/data/unit-geometry.json` with
   `tools/geom/gen.ts` and commit the regenerated file.
2. Transcribe the Zombie's forward arms, the Cavalry's rider, and the Necromancer's raised staff.
3. After regenerating, check every new layer survives the extent gate (`src/visuals/draw.rs:111`,
   parts under 0.55 px of extent are dropped) at unit scale — a part that vanishes at drawing size is
   not transcribed in practice.
4. The field is the primary surface: a part missing on the field is the defect, and the chip follows.
   Do not add anything that exists only at chip scale.

## Proof

- For each of the six brushes, a test that the silhouette now contains a layer the reference names —
  measured from the painted shape or the loop set, not from the presence of a string in the JSON.
- A test that nothing else changed: the brushes you did not touch must produce byte-identical painted
  silhouettes to before. Regenerating geometry is where collateral damage hides, so prove the rest of
  the catalogue is untouched.
- A capture of the field with those brushes drawn (`--snap-state=running-battle` after a rebuild with
  the binary mtime confirmed newer), plus a chip capture per affected tab, and your own reading.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-kit-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `tools/geom/shapes.ts` (and other `tools/geom/*.ts` the transcription needs),
  `assets/data/unit-geometry.json` (regenerated, never hand-edited), and a test module for the
  silhouette assertions. Do **not** touch `src/ui/**`, `src/demo.rs`, `src/main.rs`, or
  `src/visuals/dragon*.rs` — the wing job is separate.
- If a transcription turns out to need shader behaviour this port does not model, stop and report it
  rather than inventing the shape.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-kit-transcription.md`: per brush, the reference branch, the ops added, the
extent check result, the tests, the captures, and anything you could not transcribe faithfully.
