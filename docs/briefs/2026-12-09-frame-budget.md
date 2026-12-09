# Brief: frame budget for the full field

## The measured defect

The worst case, 5000 units plus 400 terrain props, costs 20.4 ms per frame against a 16.7 ms budget for 60 Hz. Before the four-ring contact shadow it was 18.96 ms, so it was already over. Current readings:

| case | ms |
|---|---|
| 5000 units alone | 13.96 |
| 600 units alone | 1.30 |
| 400 terrains alone | 7.37 |
| 5000 units plus 400 terrains | 20.40 |

Terrain alone is the largest single cost, and 82,720 shape ops is high for this scene.

## Goal

Bring the combined case under 16.7 ms without changing how anything looks, and report all four numbers before and after.

## Where to look, in order

1. Per-prop work that does not depend on the prop: allocation, a transform or tessellation rebuilt per prop, per-prop text or shaping, per-prop clipping set-up, or a prop silhouette regenerated instead of reused from its type.
2. Per-unit per-frame allocation in the ground and shadow path; batch it if each unit re-walks a geometry list.
3. Duplicated geometry: the same shape emitted twice, a pass drawn back and front, or a canopy emitted per unit rather than per terrain prop.

## Constraints

- Output stays pixel-identical. Render the demo field before and after with the headless `--snap` path (debug binary only; `--snap` does not exist in release) and compare dimensions, decoded pixel counts and a hash. Report a difference rather than accepting it.
- Nothing changes what is drawn, the colours, the ratios, or the shadow's 0.144 composite.
- The bench stays honest: a number still over budget is reported, not asserted away. A bound that moves down is welcome, a bound that moves up is not.
- Files: `src/battle/ground.rs`, `src/battle/terrain_layer.rs`, `src/battle/canopy_front.rs`, `src/visuals/canopy.rs`, `src/sim/terrain.rs`, and the bench. Other lanes hold `src/dev/`, `src/main.rs`, `src/demo*.rs`, `src/run*.rs`, `src/ui/`, `src/audio/`, `src/sim/robustness_tests.rs` and `src/sim/mod.rs`.

## Report

The four numbers before and after, what each fix was, the pixel comparison, and whether the combined bound now passes.