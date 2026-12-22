# Character visual fidelity audit (read-only)

Base `273a562` on branch `fix/perfection-pass`. No production edits. Bundle ref: `docs/research/assets/c3e6031.pretty.js` (c3). Unit shader constants live in the expanded string at `c3:22213` (`BODY_C`, `BODY_R`, `EYE_Y`, `OL_BASE`, `BEAN_LIFT`, `BEAN_REACH`, `UNIT_EXTENT`); `beanFace`/`beanBody`/`beanFeet`/`beanHelmet`/`beanHeadgear` are defined later in the same shader string.

## 1. Pipeline comparison (port vs bundle)

Bundle (c3:22213): one quad per unit, `UNIT_EXTENT = vec2(3.0, 2.0)` body radii, centred `BEAN_LIFT = 1.345` above feet; body is an ellipse `BODY_R = vec2(1.02, 1.125)` centred `BODY_C = (0, -1.345)`; outline `OL_BASE = 0.0873` body radii scaled by `INKW = clamp(u_inkRadius / v_radius, 0.2, 2.0)`; feet reach `BEAN_REACH = 0.75`; eyes at `EYE_Y = -1.66`, `ex = 0.28*s`, `er = 0.3*s`. Port (`frame.rs`, `skeleton.rs`, `pose.rs`, `layers.rs`) mirrors these constants and the quad/radius math (`r = quad/6`), so the *frame* is faithful.

Where the port diverges is in *kit/layer painting*: the port transcribes SDFs into closed loops in `assets/data/unit-geometry.json` and paints them as filled/stroked paths in Rune, whereas the bundle paints with `paint`/`inked` premultiplied-over in GLSL with per-pixel aa. That is class (b) — approximation, not a bug.

## 2. Findings (ranked)

### A. Exact fixable bugs in the port

1. **Eye stroke width regression risk (recently touched).** `eye_close.rs` strokes the shut eye at `0.065 * f.body_radius()` in body-radii units, but the bundle's closed eye is `sdSegment(...) - 0.065 * s` where `s` is the face size scale (0.3-ish), i.e. ~0.02 body radii, not 0.065. PR #196 claimed "eye stroke width" fix; verify the multiplier is `0.065 * s` not `0.065 * r`. File: `src/visuals/eye_close.rs:40`.
2. **Giant eye Y hash** was fixed in 2026-12-16 (HASH_X/HASH_Y split). Confirm `giant_eye.rs` still uses separate multipliers (43758.5 / 24634.6). If a lane reverted it, re-apply.
3. **Contact shadow.** Bundle paints a soft shadow ellipse under every unit (`MINE_SHADOW`-style, unit shadow under feet). Port's contact shadow lives in `battle/contact_shadow_tests.rs` + ground layer; check `ground.rs`/`effects` for shadow radius = body radius * ~1.2 and alpha ~0.22. Likely under-tuned; not verified here.
4. **Team tint / palette.** Bundle colours accents from `u_palette` by name (archer purple 171,135,196; flee 228,214,238). Port `palette.rs` must map these exactly; spot-check archer and a few named units against the bundle look tables (`look.color`).

### B. Approximations needing best-effort (Shape primitives)

5. **No radial gradient / erase in Rune Shape.** Bundle uses `paintFaded`, `paint` with aa, smin blending, and `discard`. Port can only fill/stroke polygons, so contact shadows, sickly buboes, wear marks, and the water ripple are approximated. Best-effort: pre-bake soft edges as multi-ring polygons or accept hard edges.
6. **Outline handling.** Bundle `inked()` paints outline then fill with `rim(c)` (ink or 42% mix). Port strokes then fills; ordering and blend differ slightly. Acceptable.
7. **Pose coverage.** Port has named poses (Rest, Walk, Attack, etc.) via `silhouette_pose`. Bundle branches on pose.y (attack), walk.x (stride), z (dazed), w (signature). Verify all poses the sim emits (gallop, crouch, hatless, kindled, blind, dead) resolve to a named pose in `desc.rs`/`pose.rs`; missing ones fall back to Rest (silent). Search `Pose::` variants vs `named_pose`.

### C. Unknown / unpublished channels

8. **`romanV` looks (0-5)** are a documented divergence (PARITY row 35). Bundle ships 6 Roman looks; port may only ship 1-2. Accepted.
9. **Skeleton ribs, wear marks, sickly buboes** are bundle features present in shader; port has `skeleton.rs` and wear code in `draw.rs`? Check `visuals/draw.rs` for wear/sickly paths — likely missing (no `sickly` field in LayerDesc). Verify.
10. **Unpublished pose channels**: `v_more.w` (sniper bolt, Roman shield drum, knight lance) and `v_walk.w` (mood). Check `motion.rs`/`pose.rs` for these.

## 3. Regression check #191-#197

- #191 flying hats: `battle/effects/hats.rs` new; no unit-body change. Low risk.
- #192/#193 near-miss duck + eye close: `eye_close.rs`, `frame.rs` duck, `silhouette.rs`. Risk: duck factor scaling eyes/bodies. Verify `duck` field plumbed into draw. `field_duck_tests.rs` exists.
- #194 peel pool: effects only.
- #195 alight/kindled: `visuals/draw.rs` likely gained kindled tint. Check.
- #196 hat height/shadow + eye stroke: `hats.rs`, `eye_close.rs`. The eye stroke multiplier noted above.
- #197 water: sim only.

No obvious regression in unit body; eye stroke multiplier is the one to verify.

## 4. Prior report factual errors

- `2026-12-16-visuals-fixes.md` §1 cites `giant_eye.rs:48-50` and `:62-69`; current file may have shifted. Verify line numbers before relying.
- `2026-12-16-visuals-fixes.md` §6 geometry hash `3055eadb87a5...` — re-verify against current `unit-geometry.json` (may have changed after #191-#197 if geometry regenerated; likely not).
- Bundle citation style: reports sometimes cite `c3:22213` (file line) vs expanded shader line. Always cite file line `c3:22213` for the unit shader string, as the report itself notes. Keep consistent.

## 5. Recommended fixes (ranked, parallel groups)

Group 1 (visuals core, single owner): eye stroke multiplier fix in `eye_close.rs`; verify giant_eye multipliers; add missing pose branches in `pose.rs`/`desc.rs`.
Group 2 (palette/kit): audit `palette.rs` accent colours against bundle `look.color` for all brushes; add sickly/wear if missing.
Group 3 (contact shadow): tune ground shadow radius/alpha; add test in `contact_shadow_tests.rs`.
Group 4 (documentation): update PARITY row statuses; add citations.

Each fix needs fail-on-old tests and capture verification (user opt-in) before merge.

## 6. Accepted divergences (do not chase)

Roman looks 0-5 (only 1-2 shipped), sample bank, unpublished pose channels, radial-gradient/erase limitations, skeleton rib approximations. These are recorded in PARITY and should stay.

## Summary

The frame/constants are faithful; the main risks are (a) the eye-stroke multiplier in the recently touched `eye_close.rs`, (b) missing pose branches falling back to Rest, (c) missing sickly/wear overlays, and (d) contact-shadow tuning. No production changes made.
