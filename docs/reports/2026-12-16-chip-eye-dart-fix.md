# 2026-12-16 — Giant pupil sign fixed, chip pupil near-centred

Brief: `docs/briefs/2026-12-16-chip-eye-dart-fix.md`. Audit: `docs/reports/2026-12-16-chip-eye-dart.md`.
Implementation only: source, geometry, pins, PARITY, captures, gate. No commits, no pushes.

## Verdict

The mirrored pupil placement is fixed at its root: the authored rest pupil now sits at
`-2.3325` body radii (disc centre `+ REST_LOOK*GIANT_HEAD`), and `pupil_part` carries it by
`+look*GIANT_HEAD`, matching the shader's `sdCircle(e - look)` (shader 25137-25154) at every seed and
time. `HASH_X 43758.5` / `HASH_Y 24634.6` are unchanged; the Y constant was never the bug.
The Mythical chip pupil moved from **0.73 px above** the disc centre at 1x (sweep4) to **0.50 px
below** it, against the reference sprite's **0.225 px down**; it no longer sits against the top edge.
The remaining 0.275 px at 1x is the live-vs-baked residual, not a sign error.

## 1. Code and geometry changes

- `src/visuals/giant_eye.rs:31` — `PUPIL_AT` re-authored from `[0.2, -2.4075]` to
  `[0.45, -2.3325]`, the disc centre `[0.325, -2.37]` plus `REST_LOOK*GIANT_HEAD = (0.125, 0.0375)`.
  This keeps the eating-scale pivot on the pupil it actually draws. Dated in the comment.
- `src/visuals/giant_eye.rs:97-113` — `pupil_part` shift changed from
  `(REST_LOOK - look)*GIANT_HEAD` to `(look - REST_LOOK)*GIANT_HEAD`. The doc comment now says the
  part carries the authored pupil by `+look*GIANT_HEAD` to the shader's centre, closing in while
  eating or holding the risen size. The two hash constants are untouched.
- `tools/geom/eyes.ts:75-84` — Giant `eye.pupil` authored at `[0.45, -2.3325]`; the comment now
  states the shader places it at `+look*GIANT_HEAD` from the disc centre and shows the rest product.
- `assets/data/unit-geometry.json` — regenerated with `bun tools/geom/gen.ts` (normal generator).
- `src/visuals/tests/giant_eye.rs:8-33` — added `chip_rest_pupil_sits_where_the_bundle_draws_it`.

### Geometry diff and hash

`git diff -- assets/data/unit-geometry.json` is 38 insertions / 38 deletions in two places: the
Giant `eye.pupil` primitive centre `[0.2,-2.4075] -> [0.45,-2.3325]` and its 16 marched loop points,
each shifted by `(+0.25,+0.075)` and re-rounded. No other brush, layer, pose, walk table or SDF
moved; `gen.ts` needed no change. SHA-256 of the regenerated file:
`5552caff8d28c8bb980b50718b49471db7b89f34a8ee14d8d2ed919ebd36f607`
(was `3055eadb87a550321409d99c1d35a1e47a91cff847c5427f1a7a7d0416d94874`).

### Fail-on-old proof

The new test was added **before** the source fix and run on the old source:

```
test visuals::tests::giant_eye::chip_rest_pupil_sits_where_the_bundle_draws_it ... FAILED
chip pupil -0.07421889 body radii, bundle 0.07421875
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1530 filtered out
```

After the fix the same test passes:

```
test visuals::tests::giant_eye::chip_rest_pupil_sits_where_the_bundle_draws_it ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1530 filtered out
```

The test reads the drawn centre as `PUPIL_AT - EYE_DISC_AT + pupil_part(&Motion::REST).shift`, so
both the authored offset and the sign are load-bearing; no assertion was relaxed.

### Re-recorded pin

`src/visuals/tests/kit_untouched.rs` pins 23 brushes by an FNV-1a hash over their loops, layers and
poses. The Giant pupil loop moved, so the Giant pin was re-recorded on 2026-12-16 from the
regenerated file: `0x0a3eafc5 -> 0xf3697d99`, with the date and reason in both the file comment and
the inline entry comment. The other 22 pins and the count assertion (23) are unchanged.
`PUPIL_AT` is a constant used as the eating-scale pivot, not a test assertion; its update is dated
in its own comment. No hash assertion was weakened.

## 2. Captures and 1x measurement

Rebuilt `target/debug/battle-draw` first: binary mtime `17:43:49 SGT`, newer than
`src/visuals/giant_eye.rs` (`17:41:18`), `assets/data/unit-geometry.json` (`17:41:57`) and the test
files. Both frames were snapped one at a time with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<state>`
under the focus wrapper; frontmost stayed `ChatGPT` before and after. Native captures are
2560x1440; 1x copies were downscaled with `sips -z 720 1280` to exactly 1280x720.

- `docs/research/captures/2026-12-16/chip-eye-dart/palette-mythical.png` (2x),
  `1x/palette-mythical.png` (1280x720), `1x/chip-eye-1x.png` and `1x/chip-eye-crop.png` (12x
  inspection zoom of the same 1x pixels).
- `docs/research/captures/2026-12-16/chip-eye-dart/giant-swing-overhead.png` (2x),
  `1x/giant-swing-overhead.png`, `1x/giant-eye-1x.png` and `1x/giant-eye-crop.png`.

Measurement used raw RGB from the 2x PNGs via `ffmpeg -pix_fmt rgb24`: the ivory disc fill is
`(253,253,251)` (tile background pure `(255,255,255)` is excluded) and the ink pupil fill is
`(95,90,102)`. Disc centre is the bbox midpoint; pupil centre is the centroid of ink pixels inside
the bbox.

| frame at 1x | disc centre | pupil offset from disc centre |
|---|---|---|
| sweep4 (before sign fix) | `(542.75, 666.75)` | `(-0.104, -0.729)` px, pupil above |
| this fix | `(542.75, 666.75)` | `(+0.114, +0.500)` px, pupil below |
| reference sprite (audit) | `(40.5, 28.5)` in its 2x crop | `(+0.045, +0.225)` px down |

The 1x verdict from `1x/chip-eye-crop.png`: the pupil is near-centred and slightly low inside the
white disc, not touching the top edge. The measured before/after vertical step is `+1.229 px` at
1x; the audit predicted `+0.922 px` from the two hashes alone, the difference being pixel
quantisation of the small pupil disc (about 1.5 px radius at 1x). The remaining `0.275 px` down
against the reference is the live-vs-baked residual the audit identified; the sign is now correct.

The `giant-swing-overhead` crop shows the battle Giant's pupil to the right and slightly below its
disc centre, inside the disc, consistent with a non-rest dart. A still **cannot attribute the Y
destination** to a seed or time: the bundle's chip sprite contains no runtime seed/time and the
battle units each carry their own seed; the picture only measures where the pupil sits against the
disc. It proves the pupil is inside and not mirrored against the rim, not which hash beat drew it.

## 3. PARITY edits and scripted counts

- Row 35 (feature and bucket tables): the geometry hash was updated to `5552caff8d28...` with the
  dated Giant-pupil-only reason; the 23-brush pin re-record is named. Status stays `differs`
  (accepted divergence), text otherwise intact.
- Row 39: citations widened to the new line ranges; text now records `+look*GIANT_HEAD`, the
  `sdCircle(e - look)` placement and the 2026-12-16 sign fix. Status stays `match`.
- Row 89: text now records the baked-sprite-vs-live-unit mechanism, the measured `+0.50 px` down
  against the reference `+0.225 px down` (0.275 px residual), and the before value `-0.73 px up`.
  Status stays `match` under the repo's sub-pixel/feature-complete convention (cf. row 118).
- Section 1 script-check note gained a dated sentence; no status moved.

Script check over both tables (`bun` script, temp dir, deleted this turn):

```
rows=124 statuses={"match":81,"differs":36,"invented":6,"missing":1}
bucketTotal=37 buckets={"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}
```

Unchanged from the brief's 124 / 81 / 36 / 1 / 6 and 23 / 10 / 4 = 37.

## 4. Formatting and gate

`cargo fmt` then `cargo fmt --check` passed before the captures. One unpiped gate run through
`scripts/gate.sh` to `/tmp/bd-chip-eye-dart-gate.log`; `cargo fmt --check`, `cargo clippy`, `cargo test`
and `cargo build --release` all ran there.

```
GATE_EXIT=0
test result: ok. 1514 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 94.96s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 37.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Both changed-proof tests passed inside the suite:

```
test visuals::tests::giant_eye::chip_rest_pupil_sits_where_the_bundle_draws_it ... ok
test visuals::tests::layers::kit_untouched::untouched_brushes_paint_byte_identical_silhouettes ... ok
```

Clippy reported warnings only (9 in the lib, 1 in the bin, 7 in the lib test), all in files this
change does not touch. Release build finished in 21.13 s.

## 5. Limits

- The chip sprite's build-time seed/time is absent from the bundle, so only the position against
  the disc is measurable in a still; no seed or time is attributed from the picture.
- The pupil is about 1.5 px radius at 1x, so centroid measurements quantise to roughly ±0.25 px;
  the 0.275 px residual and the sign verdict are robust to that, the exact 0.922 px prediction is not.
- No commits, no pushes, no GUI launch; the only launched process was the non-activating `--snap`
  binary under the focus wrapper.
