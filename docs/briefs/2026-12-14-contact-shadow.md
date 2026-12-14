# 2026-12-14 — the contact shadow: 0.144 or 0.3, measured on the reference's screen

## Why

`PARITY.md` row 93 records the unit contact shadow as a divergence: "four flat ellipse fills from the rim in,
compositing to 0.144 at the centre against the shader's radial 0.3". The 0.3 is the shader constant
(`c3:22213`, shape 9: `(1-smoothstep(0.5,1.5,|p|))*0.3`); the 0.144 is what our four fills compose to.

That comparison is between a **shader formula** and **our composited result**, which is the same class of error the
Snake, katana and boots rows each carried: a number from one place set against a number from another. The reference
screenshot is the rendered truth — if its shadow centre measures near 0.3, ours is half as dark and this is a real
visual defect worth fixing; if it measures near 0.144, our fills are right and the row should say the shader
constant is not what the screen shows.

## What to measure

1. **The reference's rendered shadow.** In `docs/research/screens/05-battle-drawing.png`, find a unit standing on
   bare ground and measure the shadow's centre alpha and its profile out to the rim — the row already quotes a
   spread of ~50 × 7 px at radius 8.63, so use the same unit and the same method if it is written down. If the
   screenshot's ground is not white, convert the sampled colour to an alpha against the ground colour the way the
   row's 0.144 was obtained, and state the conversion.
2. **Ours, the same way.** Capture a scene with a standing unit on bare ground (`--snap-state=bestiary` or
   `kit-field`, whichever has clean ground), downscale to 1280×720, and sample the same centre and profile.
3. **Compare profiles, not just centres** — the shader falls off as `1-smoothstep(0.5,1.5,|p|)`; four flat ellipses
   cannot match that shape exactly, and the question is how far ours is and whether the difference shows at 1×.

## What to change

- If the reference's centre is clearly darker than ours, raise the fills so the centre composites to the measured
  reference alpha (state the per-fill alpha and the composite arithmetic), keep the spread and depth the row
  measured, and re-capture to show the new shadow at 1×.
- If the reference matches ours, change no drawing code: rewrite row 93 to say the shader's 0.3 is a formula the
  screen does not show, cite the sampled pixel values, and keep the flat-ellipse approximation as the accepted
  divergence with its real numbers.
- Either way, a test pins the composited centre alpha so a future fill change surfaces.

## Proof

- The sampled pixel values (reference and ours), the alpha conversion, and the profile at 2-3 radii.
- A 1× capture of a standing unit's shadow after any change, plus your own verdict on whether the difference is
  visible at 1280×720.
- `cargo fmt` then `cargo fmt --check` if Rust changed; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-shadow-gate.log`, only if drawing code changed. Report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/battle/ground.rs`, `src/battle/field.rs`, `PARITY.md` row 93, and one test module. Do **not**
  touch `src/ui/**`, `tools/geom/**`, `src/visuals/**` or anything another lane owns.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-14-contact-shadow.md`: the two measurements, the conversion, the profile comparison, what
changed or why nothing did, the test, and the rewritten row if the verdict is "no change".
