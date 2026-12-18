# Duck eye-close layer exact recipe

Bundle: `c3e6031.pretty.js` (`c3`). Base: `f1c621c`.

## 1. Bundle behavior

Duck factor is computed at `c3:24198-24207`:

```
const Et = w - u.flinchAt[i];
this.duck = isMelee(c) && u.flinchAt[i] > 0 && Et >= 0 && Et < 0.61
  ? (Et < $ ? Et / $ : 1 - V((Et - $ - 0.15) / 0.4))
  : 0;
```

Constants: `$ = 0.06` (`c3:23778`), window `0.61`, clamp `V` (`c3:23763`), melee gate `Object(j.f)(c)` where `c = O.c[u.type[i]]` (`c3:23852`). Duck drives both sizeY (`gt * (1 - 0.5 * vt)` at `c3:26215-26227`) and eye close in the same draw pass.

Eye-close formula is in `beanFace` (`c3:22213` shader, JS `beanFace`):

```
float closed = daze > 0.2 ? 0.0 : hacking ? 1.0 : sickly ? max(shut, 0.5) : shut;
if (closed > 0.75) {
  paint(acc, sdSegment(g, c - vec2(rr * 0.9, 0.0), c + vec2(rr * 0.9, 0.0)) - 0.065 * s, INK, aa);
  continue;
}
h *= 1.0 - closed;
```

Here `shut` is the `duck` value passed into `beanFace` as its `shut` argument. Eye channels affected: eye height `h` scales by `1 - closed`; when `closed > 0.75` the whole eye becomes a horizontal ink segment and the pupil is skipped. Interplay: daze disables close (`0.0`), hacking forces fully shut, sickly takes `max(shut, 0.5)`. Duck close combines with existing eyeDart/blind only through size/height; no separate eye layer or sprite channel changes. No color constant beyond `INK` for the shut line; pupil path is skipped via `continue`.

## 2. Production renderer map

Current production (`src/visuals/draw.rs`, `frame.rs`, `motion.rs`): eyes are static layer geometry tagged `eye` / `eye.pupil` (`draw.rs:129-139`, `layers_colour.rs`). `Frame::duck` (`frame.rs:95-99`) only scales sizeY (`frame.rs:113`); it does not touch eye geometry. `Motion::duck` exists (`motion.rs:106-107`). There is no `closed`/`shut` eye path, no eye-height transform, and no eye-close layer. `blind`/eye-shot (`sim/step_move.rs`, `defs_flags.rs`) affect AI/sight, not rendering. `eyeDart` is Giant-only (`giant_eye.rs`).

Minimal edit recipe (not a small transform-only change):
- Add a `shut: f32` (or reuse `duck`) transform in `Frame` that, when `closed > 0.75`, skips/hides `eye` and `eye.pupil` layers and draws a horizontal ink segment; otherwise scale eye-layer vertical coordinates by `1 - closed`. Requires either layer filtering in `draw_layers` (`draw.rs:82-102`) or new eye geometry.
- `draw.rs`: in the layer loop, if tag starts with `eye` and `m.duck` produces `closed > 0.75`, skip those layers and append a segment path. Need a new helper in `geo_shapes`/`draw` for the shut line.
- Estimated 120-180 lines across `frame.rs`, `draw.rs`, `geo_shapes.rs`, plus tests. Split: `frame.rs` 40-60, `draw.rs` 40-60, geometry helper 30-40, tests 40.

## 3. Deterministic tests

New `src/visuals/tests/duck_eye.rs` (<=200 lines):
- melee in-window flinch changes eye-close output (eye points/layers differ vs rest)
- non-melee unchanged
- expired (`Et >= 0.61`) unchanged
- interplay: daze/hacking/sickly overrides if modeled; otherwise duck only

Fail-on-old: remove shut filter/scale in `draw.rs`; `melee_unit_eye_closes_in_window` fails on point/layer diff. Controls unchanged otherwise. Golden digest likely unchanged (no new RNG, draw order same). Capture needs coordinator-only (no GUI).

## 4. PARITY / risk

Row 4 stays `differs` (accepted divergence); counts unchanged: 124 rows, 81/36/1/6, buckets 23/10/4 = 37. Golden digest impact likely none. Blockers: no existing eye-close layer path; new geometry/layer filtering needed; capture verification required. Eye-close is NOT bounded as a small follow-up; it is a render-phase item with new shape logic.

## 5. Factual-error check

Prior reports (`flinch-duck.md`, `flinch-duck-recipe.md`) accurately state eye-close is not ported and sizeY duck is wired. No factual errors found. One nuance: `flinch-duck.md` changed-file list omits `src/visuals/motion.rs` growth but that is already noted; not an error.

Report path: docs/reports/2026-12-18-duck-eye-close-recipe.md