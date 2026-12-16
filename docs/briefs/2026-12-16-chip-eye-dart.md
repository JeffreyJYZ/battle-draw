# 2026-12-16 — F4 watch item: Mythical chip pupil at the top edge after the Y hash fix

## Why

Sweep 4 (`docs/reports/2026-12-16-scene-sweep-4.md`, finding F4) photographed the `palette-mythical`
chip and the Giant scenes after the row-39 fix (Y hash multiplier `24634.6` instead of `43758.5`).
On the Mythical chip the one-eyed creature's pupil now sits at the very top edge of the eye (old
centred); Giant scenes shifted at most a couple pixels. A still cannot attribute the Y destination or
tell whether the chip pupil position is what the bundle draws, so F4 is an unresolved watch item.

## What to establish (read-only)

1. What the bundle actually draws for `.tool .unit-icon` / palette chip art: does the chip use the
   same `eyeDart` shader (`c3e6031.pretty.js:2299-2306` / shader lines 2714-2721), and with what
   `seed` / `time` / `dart_seed`? Read `1ba73cf.js` chip rendering and the bundle's unit shader
   inputs. Quote file:line(s).
2. What ours does for the chip: `src/ui/chip/unit.rs`, `src/visuals/draw.rs`, `src/visuals/motion.rs`
   default `dart_seed`/`time`, `src/visuals/giant_eye.rs::eye_dart`/`look`/`pupil_part`. Quote lines.
3. Compute/derive the expected pupil look offset for the seed/time each side uses at the snapshot
   time, with both the old (43758.5) and corrected (24634.6) Y constants: does the corrected Y put
   the pupil at the top edge for seed 0/time 0? Does the bundle chip use the same seed/time, a
   different per-brush seed, or no dart at all (rest look)? Compare against the reference screenshot /
   chip if available (`docs/research/screens/`).
4. Reachability and size: is the chip drawing on the normal path in every editor frame? State the
   exact expected look `(x, y)` and its visual offset in pixels at chip size, and whether the new
   top-edge pupil matches the bundle or is a port artifact from default seed/time.
5. Verdict: either "bundle-exact, no defect — the chip draws the same shader with seed X/time Y" with
   evidence, or "mismatch — chip should use seed/time Z / no dart" with the exact fix and a test that
   fails today, plus whether the same seed default affects Giant scenes.

## Rules

- **Read-only.** One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell
  with `sleep`.

## Report

`docs/reports/2026-12-16-chip-eye-dart.md`: bundle chip rendering path with lines, ours, computed
look offsets, pixel size, verdict and any failing assertion.
