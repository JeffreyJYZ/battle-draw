# 2026-12-14: editor terrain preview against the bundle's cited rule

Read-only audit. No build, no cargo, no capture, no source edits. Sources: `docs/research/assets/c3e6031.pretty.js`, `src/editor/canvas.rs`, `src/editor/pointer.rs`, `src/sim/{terrain,spawn,snapshot_rebuild}.rs`, `src/battle/terrain_layer.rs`, `src/battle/terrain_layer_props.rs`, `src/battle/terrain_stamps.rs`, `src/visuals/silhouette.rs`, `tools/geom/{masks,shapes}.ts`, `PARITY.md`, `SIM.md`.

## 1. What the bundle's cited lines actually say

```
9427: const bt = 0.75;
9432: vt(this, "radius", 14),
9473: this.radius = Object(X.c)(this.radius * Math.exp(0.0015 * -t.deltaY), 4, 160)
9535: const r = this.tool.tool;
9536: if ("wall" === r.kind)
9539:   void this.sim.paintWall(n, o, n, o, this.radius * bt)
9546:   this.sim.paintWater(n, o, n, o, this.radius),
9556:   this.sim.paintIce(n, o, n, o, this.radius),
9566:   const t = this.sim.paintMines(n, o, n, o, this.radius);
9616:   this.sim.paintWall(this.lastX, this.lastY, e, n, this.radius * bt);
9704: const o =
9705:   this.radius * ("wall" !== this.tool.tool.kind || this.eraser ? 1 : bt) * n;
9707: ((this.cursor.style.width = this.cursor.style.height = "".concat(2 * o, "px")),
9709:  (this.cursor.style.transform = "translate("
9710:    .concat(t * n - o, "px, ")
9711:    .concat(e * n - o, "px)")),
```

Constants at those lines: brush radius `r` defaults to 14 and the wheel clamps it to 4..160; `bt = 0.75`; the wall brush paints at `0.75 r` on down and on drag; water, ice, mines and peel paint at `r`; the cursor circle is `2 r` across, or `1.5 r` for the wall tool, times zoom. The cursor circle tracks the painted radius exactly, including the wall's 0.75 factor and its exception in erase mode.

Those lines state no terrain preview stamp size, no stroke spacing and no sample step. The bundle paints terrain into grids, not stamps: `paintWall` delegates to `walls.paintCapsule(t, e, n, o, r, ...)` at `:6973`, water and ice to `paintCapsule` at `:7025` and `:7030`, mines to `mines.paint` at `:6976`. The capsule walk is over grid tiles with `d = Math.max(r, 0.5 * this.tile)` (`:1012-1038`). The terrain tool records at `:9752-9786` carry only `kind` and `color`, no `brushSpacing`. The only area-and-spacing rule in the bundle is the unit painter at `:8800-8815`: `spacing = brushSpacing`, cell `spacing^2 * Z`, `d = max(r, 0.5 * spacing)`, area `PI*d*d + 2*d*len`. That is not one of row 101's citations.

## 2. Our rule

- Brush radius and wall factor: `theme::DEFAULT_BRUSH_SIZE = 14`, `MIN = 4`, `MAX = 160`, `WALL_BRUSH_FACTOR = 0.75` (`src/ui/theme.rs:146-150`). `stroke_width` stores `brush_size * 0.75` for the wall brush and `brush_size` otherwise (`src/editor/pointer.rs:103-109`, applied at `:29-33`). `ring_diameter` uses the same factor and is `2 * width` (`pointer.rs:114-120`). At zoom 1 this is the bundle's cursor formula.
- Preview stamp size: `draw_stroke` uses `radius = st.width.max(terrain::terrain_radius(kind) * 0.5)` and `scale = 12.0 * radius` for mines, else `6.0 * radius` (`src/editor/canvas.rs:155-160`). `terrain_frame` maps `scale / 6` points per authored mask unit (`src/visuals/silhouette.rs:80-83`).
- Kind radii: Wall 14, Water and Ice 20, Mines 9.45, Banana 16, Barrel 9, Tree 5.5 (`src/sim/terrain.rs:136-145`).
- Stroke spacing: `stamp_spacing` gives Tree 30, everything else `max(2 * kind_radius, 6)`, so Wall 28, Water and Ice 40, Mines 18.9, Banana 32, Barrel 18 (`terrain.rs:159-164`).
- Sample step: `spacing_stamp_points` puts the first stamp at `spacing * 0.5`, then advances by `spacing` until the budget or the end of the stroke, and a zero-length stroke gets one stamp (`src/sim/spawn.rs:218-249`). Budget is `floor((PI*d*d + 2*d*len) / (spacing^2 * sqrt(3)/2))` with `d = max(st.width, spacing * 0.5)` (`spawn.rs:30-52`).
- `spawn_terrain` uses those same four numbers and the same walk (`spawn.rs:340-364`), and the snapshot carries the radius through unchanged (`snapshot_rebuild.rs:114`). So our preview's stamp positions, count and footprint radius equal our battle field's by construction.

## 3. Comparison

The 0.75 rule is the same rule, but it lives in `pointer.rs` and `theme.rs`, not in `canvas.rs:120-190`; the preview sees it already folded into `st.width`. Row 101 cites `canvas.rs:120-190` and `canvas.rs:182` for it, but `:182` is the tree canopy fill, while the `terrain_layer::draw` call is at `:173`.

Spacing and sample step are a port-level approximation. The bundle's cited lines paint terrain into grid capsules and define no stamp spacing or sample step for terrain. Our preview and our field share the approximation, so their agreement says nothing about the bundle.

Preview against our own field: for Wall, Water, Ice, Tree and Banana the preview reaches the same draw path with the same radius and frame (`:167-173`, `:183-193`, `:195-200` against `terrain_layer.rs:142-157` and `terrain_layer_props.rs:37-51`). For Mines and Barrel it does not. The preview calls `visuals::draw_terrain` at `12r` and `6r` scale with no cap (`canvas.rs:156-160`, `:195-200`); the field calls `terrain_stamps::mine` and `terrain_stamps::barrel`, which cap the art at the kind's fixed radius, `min(radius, 9.45)` and `min(radius, 9)` (`terrain_stamps.rs:58-62`, `:134-137`, `terrain_layer_props.rs:47-50`). The preview object grows with brush width; the object that lands does not.

## 4. Constants that move, and whether it shows at 1x

- `WALL_BRUSH_FACTOR = 0.75`: no change. Both the bundle and our editor scale the wall stroke and its cursor by the same number.
- The `0.5` in `max(width, terrain_radius(kind) * 0.5)` (`canvas.rs:155`, `spawn.rs:350`): a port-only floor, absent from the bundle's paint calls, which pass the brush radius directly. It binds when `width < 0.5 * kind_radius`. At brush size 4 the Water and Ice stamp is 20 px across against an 8 px stroke and an 8 px cursor ring, 2.5x; Wall is 14 px against a 3 px stroke and a 6 px ring, 2.33x; Banana 16 px against 8 px, 2x; Mines 9.45 px against 8 px, 1.18x; Barrel 9 px against 8 px, 1.125x. Tree's floor of 2.75 never binds at the minimum brush size of 4. At the default brush size of 14 no kind binds. Both preview and field apply this floor, so it is a divergence from the bundle's brush-radius rule, not a preview-versus-field disagreement.
- The `12.0` and `6.0` scales with no preview cap, against the field's `9.45` and `9` art caps: at the default width of 14 the preview mine art is about 14 px in radius and the field mine caps at 9.45 px, 1.48x; the preview barrel frame is about 14 px and the field barrel caps at 9 px, 1.56x. At the maximum width of 160 the ratios are about 16.9x and 17.8x. At the minimum width of 4 both are at the floor, so they agree. These are visible at 1280x720: a stamp drawn at 14 px in the editor lands as a 9.45 px mine, and a 160 px brush previews a 160 px mine that lands as 9.45 px. Here the preview stamp does differ from the stroke that lands.

## 5. Verdict on row 101

Not a match. The row's status "differs" stands, but both halves of its justification are wrong: the cited bundle lines establish the wall factor and the cursor, not a preview stamp rule, and the phrase "follows the field's rule (stroke width or half the kind's silhouette)" describes our own `spawn_terrain`, with the half-silhouette floor being port-only. There is one real mismatched size class, mines and barrel, plus a small-brush floor shared by preview and field.

Proposed replacement for `PARITY.md:127`:

```
| 101 | Editor terrain preview | differs | `editor/canvas.rs:146-204`, `editor/pointer.rs:103-109`, `:114-120`, `sim/spawn.rs:218-249`, `:340-364`, `battle/terrain_layer_props.rs:26-51` | `c3:9427`, `:9539`, `:9616`, `:9700-9712`, `:6970-7031`, `:8800-8815` | brush radius 14 default, 4..160; the bundle's `bt = 0.75` scales both the wall stroke (`:9539`, `:9616`) and its cursor (`:9700-9712`), which our editor applies when a stroke is stored (`WALL_BRUSH_FACTOR`), not in `canvas.rs`. The bundle paints terrain into grids, capsule paints for wall, water and ice (`:6970-7031`, `:1012-1038`), and defines no terrain stamp spacing or sample step at these lines. Our preview uses the port's stamp approximation: spacing twice the kind radius (Tree 30), first stamp at spacing/2, step spacing, budget `PI*d*d + 2*d*len` over `spacing^2*sqrt(3)/2`, footprint radius `max(stroke width, half kind radius)`. Preview and `spawn_terrain` share those numbers, so they agree for wall, water, ice, tree and peel. Divergences at 1x: the half-radius floor makes a brush-4 water stamp 20 px against an 8 px stroke in both preview and field, and mine and barrel art is uncapped in the preview at `12r`/`6r` scale but capped at 9.45/9 px in the field, so a default-width-14 mine previews at about 14 px and lands at 9.45 px. Ice cracks and water crests stay static in the preview because the editor has no `World` (`snapshot_rebuild.rs:92`) |
```

The two summary rows carry the same wrong claim and should follow the same correction:

- `PARITY.md:177`: `| 101 | differs | accepted divergence | the editor previews its own stamped terrain approximation; the wall's 0.75 factor and cursor match the bundle, but mine and barrel art is uncapped in the preview against the field's fixed 9.45/9 px caps |`
- `PARITY.md:219`: item 11 keeps its point about battle-time state, but "the preview draws the same geometry, colours and shading the field draws" should be narrowed to wall, water, ice, tree and peel; mine and barrel preview art uses `visuals::draw_terrain` with no cap where the field uses `terrain_stamps` with one.
