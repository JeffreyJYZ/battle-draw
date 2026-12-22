# Uncommitted bug-fix diff review

Branch `fix/perfection-pass`, base `273a562`. Static, read-only review. No build, test, gate, or GUI run.

## Findings

### 1. Formation force ignores the bundle's `pathing == 0` gate

`src/sim/flock.rs:142-145` calls `formation_delta` unconditionally, while the bundle applies formation only when `0 === u.pathing[i]` (`docs/research/assets/c3e6031.pretty.js:16943`). The port already records that `pathing = 1` bypasses standoff and flock (`src/sim/step_move.rs:21-25`; bundle `:3964`, `:11842`, `:14001`), so a dodging or path-routed unit still receives formation force and can be pulled away from its forced goal.

Bounded fix: carry the pathing state into `formation_delta` or skip the formation force at the call site when pathing is active. Add a test where a charging or routed unit has pathing set and formation force is zero.

### 2. Charge release is implemented with the wrong conditions and omits intel front update

`src/sim/formation_sync.rs:11-30` ends a charge when the targeted member is alive and inside `CHARGE_RANGE`. The bundle requires `contactAge[g] > 3 && 0 === inContact[g]` before clearing charging (`docs/research/assets/c3e6031.pretty.js:5901-5913`), and on release updates `front[g]` from the recorded intel position when `hasIntel[g]` is set. The port's `Cohort` has no `contactAge` or `inContact` state (`src/sim/world.rs:64-95`), so current release timing and post-charge facing can diverge from the bundle.

Bounded fix: add contact age and in-contact state to `Cohort`, update them from the existing contact bookkeeping path, implement the bundle release condition, and refresh `front` from `has_intel`/intel position. Cover both charge release and the no-contact timeout in `formation_tests.rs`.

### 3. Periodic formation relayout still runs while charging

`src/sim/formation_sync.rs:31-35` relayouts cohorts on the periodic path without checking `charging`. The bundle's formation update handles the charging branch separately and skips the normal relayout path while charging (`docs/research/assets/c3e6031.pretty.js:5901-5913`). When charging, the port can therefore overwrite slot positions during the charge, even though `formation_delta` currently returns zero force for charging units.

Bounded fix: gate periodic `layout_cohort` on `!c.charging` or mirror the bundle branch ordering. Add a test that advances multiple relayout intervals during a charge and asserts slots remain unchanged until release.

### 4. Stroke seed is prefix-stable but creates correlated RNG streams for distinct strokes

`stroke_seed` mixes only width, spacing, brush, and the first point (`src/sim/spawn.rs:199-216`). The stamp loop consumes that single seeded stream per call (`src/sim/spawn.rs:137-195`). Two strokes with the same first point, width, spacing, and brush therefore receive the same RNG sequence, and the port no longer matches the bundle's sequential RNG consumption across strokes (`docs/research/assets/c3e6031.pretty.js:8803-8858`). `src/sim/spawn_prefix_tests.rs:4-39` checks only appending a collinear tail to one stroke, so it cannot both preserve the old prefix and distinguish new strokes.

Bounded fix: seed by stroke identity plus first-point state, or use a per-stroke deterministic seed combined with an existing stroke ID, while keeping the stamp-consumption order explicit. Add tests for two strokes sharing the same first point and for a stroke whose second point changes.

### 5. Plague overlay paints opaque fills over the whole unit instead of masking spots to skin

`src/visuals/sickly.rs:1-83` draws polygon circles with `FillRule::EvenOdd` and no skin mask, while the bundle masks buboes using `1.0 - smoothstep(0.14, 0.24, length(c - v_color.rgb))` and blends with alpha (`docs/research/assets/c3e6031.pretty.js:22213`). `src/battle/field.rs:221` calls the overlay after `draw_unit_pose`, so the extra fills can cover eyes, outlines, and non-body pixels rather than only body-colored texels.

Bounded fix: render the overlay through the same color-mask/compositing path as the body shader, or clip it to the body skin mask and apply alpha mixing instead of separate opaque fills. Extend `src/visuals/tests/sickly_overlay.rs` to check that outline and non-skin pixels remain unchanged.

### 6. Canvas cache key omits theme palette and canvas color

The cache key is `(strokes_content_hash, width, height)` (`src/editor/canvas.rs:26-49`). It does not include the theme palette or canvas color used to build the geometry, so a palette or background change reuses stale cached shapes. The doc comment at `src/editor/canvas.rs:19-20` also still claims the key is slice identity and length, which is false after this diff.

Bounded fix: include the active palette and canvas color in the key, or invalidate `COMMITTED` when the theme changes. Update the comment and add a cache-key test for palette change. Note that `src/ui/theme/palette.rs:113-115` currently always returns `&LIGHT`, so this is latent today, but the cache contract is still incomplete.

### 7. Determinism golden attribution is incomplete

`src/sim/determinism_tests.rs:83` records `0x1f0e_e028_92c5_7583`, and the comment at `:79-83` attributes the change only to draw-drag first-point `stroke_seed`. The same uncommitted diff also changes formation behavior, so the golden update cannot be attributed to one production change without a per-feature baseline. Earlier golden history is documented at `:60-78` but does not reconcile the new formation effects.

Bounded fix: document which committed change or feature set produced the new golden, or keep separate focused behavior tests so the draw-spawn change does not rely on a single combined golden.

### 8. Test coverage misses the new failure modes

`src/sim/formation_tests.rs:102-145` covers slot layout and zero force while charging, but not the bundle's pathing gate, contact age/in-contact release, charging relayout skip, or intel front update. `src/sim/spawn_prefix_tests.rs` covers one collinear prefix case only. `src/visuals/tests/sickly_overlay.rs` only asserts that extra fills appear and that non-plague draws nothing extra, with no masking or compositing assertion.

Bounded fix: add focused tests for findings 1-5 before accepting the behavior as parity.

### 9. Reports and PARITY contain stale or overclaimed statements

- `docs/reports/2026-12-22-roman-formation-fix.md` states `formation.rs` is 189 lines, `unit.rs` 229, and `world.rs` 300; current files are 199, 231, and 247 lines. The file also contains a literal trailing `EOF` at line 48. Update the line counts and remove the stray token.
- `PARITY.md` still lists the formation implementation as `formation.rs (189 lines)`, which is stale against the current 199-line file.
- `docs/reports/2026-12-22-draw-drag-jitter-fix.md` describes prefix-stable stamping as a completed fix but does not disclose the correlated-stream divergence from finding 4.
- `docs/reports/2026-12-22-visual-overlays-fix.md` presents the overlay as complete but does not record the missing skin mask or opaque compositing divergence from finding 5.

Bounded fix: correct the stale counts and remove the stray token, and add explicit divergence notes or narrow the completion claims in the two fix reports.

## Verified clean areas

- The new content hash in `src/editor/canvas.rs:26-43` includes stroke count, points, width, and brush and fixes the pointer-identity cache issue for same-theme edits.
- `layout_cohort`'s slot layout and the `formation_delta` charging zero-force path have direct tests in `src/sim/formation_tests.rs`.
- The `sickly` dark-color blend (`src/visuals/sickly.rs:75-83`) is close to the bundle's `v_color.rgb * 0.35` mixed at `0.55`; the defect is the missing mask/compositing, not that constant.
- No concrete correctness regression was found in the inspected mechanical warning/cleanup changes outside the formation, spawn, canvas, and overlay findings above.
