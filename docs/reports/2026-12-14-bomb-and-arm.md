# 2026-12-14 — the bomb belongs in the hand, and the arm needs a shade

## Disposition

- **Bomb: moved.** `Grenadier`'s bomb circle moved from `[0.8, -0.795]` (face height) to
  `[1.0, -0.3]` (hand height, forward and below the body mid-line), radius kept at `0.5`.
  The fuse follows to `[0.87..1.02, -0.6..-0.85]` and the arm reaches `[0.25, -1.0] → [0.95, -0.3]`.
  Its painted centre now sits below the body's mid-height (`-0.3 > -1.345`) and forward of centre.
- **Arm shade: recorded divergence.** The accent mechanism paints one colour per layer, and the
  arm currently folds into the body layer (no accent → body tint). Giving it its own shade
  requires promoting it to its own layer, which pushes seven beans over `MAX_LAYERS` (15) and
  `MAX_OPS` (23) — e.g. brush 3 went from 15 to 16 layers. Painting the shade inside the
  existing body layer is not expressible: the body layer carries one accent for all of its ops.
  So the forearm stays the body's own colour and this is recorded as a divergence, like the
  Dragon's horns, rather than traded against the budget.

## Budget numbers

- Before: brush 3 (Grenadier) 15 layers / 23 ops at rest.
- With arm accent attempted: brush 3 16 layers (over `MAX_LAYERS` 15), plus `layers_walk`,
  `layers_shade`, `skeleton_bench` and `rifle_arm` failures.
- After (reverted arm accent, bomb move only): 1343 tests pass, 0 failed; all beans back at
  15 layers / 23 ops.

## Collateral

- Geometry change is Grenadier only (bomb position). The brushes sharing `arm()` keep their
  geometry byte-identical; their accent tables are unchanged, so `kit_untouched` still pins
  all 23 brushes. `kit_weapons` bomb probe re-recorded to `[1.0, -0.3]` with reason
  (hand-height placement).
- No other brush proportions touched (skull, katana, guard, all brushes).

## 1× crops

- Captures taken at 2560×1440 with a binary newer than `assets/data/unit-geometry.json`, then
  downscaled to exactly 1280×720: `/tmp/kit-field-1x.png`, `/tmp/bestiary-1x.png`.
- Bomb now reads as a held object at hand height rather than a nose at face height.
- Forearm remains the body's own colour (recorded divergence).