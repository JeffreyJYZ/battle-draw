# Ice sheen as a nine-stop elliptical gradient, 2026-12-15

Brief: `docs/briefs/2026-12-15-ice-sheen-gradient.md`. Audit: `docs/reports/2026-12-15-ice-sheen-audit.md`. No commits, no pushes.

## Verdict

**Not landed. The banded sheen stays.** The gradient is expressible in Rune and stays inside the terrain budget, but at 1280×720 it does not remove the 8 px steps: the lobe is still clipped to one 8 px cell column horizontally, leaving a hard 6-level edge and ragged partial cells. A local quadratic fit also drops a faint cross the banded draw keeps. Both source files were returned byte-for-byte to `HEAD`; `git diff` on them is empty.

## 1. What was attempted

Derivation, independent of the audit's rounded numbers: the phase Jacobian of `u = 0.045x - 0.027y`, `v = 0.0052x + 0.013y` has Gram eigenvalues giving singular scales 0.05253 / 0.01381 rad/px. The `s = 0.55` contour is `delta(u)^2 + delta(v)^2 = 0.9`, giving semi-axes **68.70 px major x 18.06 px minor**, major axis **58.34° from +x**. The nine audit stops were used verbatim: positions `0 / 0.471 / 0.55 / 0.63 / 0.71 / 0.79 / 0.87 / 0.94 / 1.0`, white alphas `0.350 / 0.350 / 0.340 / 0.305 / 0.245 / 0.166 / 0.081 / 0.021 / 0`.

Rune API (`rune-core/src/shape/gradient.rs`, pinned rev `a990f2b9…`): `Gradient::radial(center, [rx, ry], stops)` gives an axis-aligned ellipse; `.rotated(angle, pivot)` about the centre keeps the centre fixed and sets the rotation. `runtime/paint/shape/gradient.rs:271-278` confirms `radius[0]` lies along the rotation angle, so `[68.70, 18.06]` with 58.34° puts the major axis in the derived direction. `Shape::fill_path_gradient_with` batches all contours of one cross into one `Op::FillCompoundGradient`, so the draw costs one op per cross.

The experimental `terrain_ice_sheen.rs` enumerated even-parity phase maxima as bright crosses, assigned each live cell (`mask_at > MASK_CUT`, `inside(loops)`) to its nearest cross by normalised elliptical radius `sqrt((du² + dv²)/0.9)`, and filled each cross's cell rects with that cross's gradient. The original `bands()` draw was kept beside it as the fallback. Four tests passed on that version: derivation against the audit contour, nine stops and alphas, gradient geometry and centre on a bright field, and the budget comparison.

## 2. Budgets

| measure | banded (HEAD) | gradient (experiment) |
|---|---|---|
| ops, one 640×64 sheet | 3 | 4 |
| points, one 640×64 sheet | 360 | 348 |
| headless `terrain-field` instances | 27 331 | 27 736 (+405) |
| first frame, one snap | 25.15 ms | 17.55 ms |

The op and point counts come from `the_gradient_replaces_three_bands_at_a_bounded_cost` with `--nocapture`. Both are inside the terrain caps (`POINT_BUDGET` 512 is a per-net sampling cap and was untouched; `MAX_OPS` 23 is a unit-visual cap). The frame time is one snap frame, not a bench, and is not claimed as a speed result. Cost is not the reason for reverting.

## 3. Captures and 1× verdict

No temporary scene was needed: `terrain-field`'s brush-24 ice row (y≈272–288) carries the sheen even though its dabs are bridged. Both captures used `--snap <path>` with `--snap-state=terrain-field --settle`, rendered 2560×1440 and downscaled with `sips -Z 1280` to exactly 1280×720. Frontmost stayed `Brave Browser` before and after both runs; every launch used `RUNE_OPEN_INACTIVE=1`. The after binary was rebuilt and its mtime (22:00:55) checked against the changed source (21:59:38). Crops are 1×, never upscaled.

- before: `docs/research/captures/2026-12-15/ice-sheen/before-full.png`, `before-1x.png`, crop `before-sheen-crop.png` (96×32 at x=240, y=262).
- after: same names with the `after-` prefix and window.

Red channel, ice sheet interior base 223:

| sample | before | after |
|---|---|---|
| bright run, y=278 | x=260–266 flat **232**, edges x=259=228, x=267=227 | x=259=228, x=260–266 **234**, x=267=228 |
| same run, y=274 / y=280 / y=284 | flat 232 on every row | 234 / x=260–261=232 and x=263–266=234 / x=263–264=232 |
| faint cross, x=739–746, y=274 | 224–225 over 8 px | mostly gone, 222–224 at x=736–743 |

The gradient adds a real vertical falloff across the lobe: the before plateau is a constant 232 from y=274 to y=284, while the after lobe falls from 234 at its centre to 232 and 225 toward the sheet edge. But horizontally the support is still a single 8 px cell: 223 → 228 → 234 → 228 → 223 at y=278, a hard 6-level edge, with 232/234 fragments at y=280–284. The 8 px steps are therefore not gone, and the cell boundary is a clipped edge rather than a fade. The faint cross at x≈740 is also lost, because the local ellipse drops a lobe the banded field still samples. On the 1× verdict alone the change is not an improvement, so it is reverted.

The cause is structural: each ice dab draws its own sheen cells on its own bbox-relative grid, so one lobe is sampled by cells from several dabs with different phases. A smooth outline clip (ellipse polygon intersected with the even-odd sheet outline at fine scanline resolution) would remove the cell edges but costs far more points than the 348 measured here, which is the audit's original cost objection.

## 4. What changed on disk

Only the two report/capture sets and this report. `src/battle/terrain_ice_sheen.rs` and `src/battle/terrain_ice_sheen_tests.rs` are back at `HEAD`. Row 57 in `PARITY.md` was not touched: no land, so no row update and no count re-check. No water module, `src/ui`, `src/editor` or `tools/geom` file was touched.

## 5. Gate

`cargo fmt`, `cargo fmt --check`, then `scripts/gate.sh > /tmp/bd-ice-sheen-gate.log 2>&1` (unpiped).

GATE_EXIT=0

```
1622:test result: ok. 1420 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 92.99s
1676:test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 89.62s
1682:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
