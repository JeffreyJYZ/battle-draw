# 2026-12-16 — rows 31–57: battle chrome, unit visuals, effects and terrain shading

Read-only audit. No source edits, no captures, no cargo or build, no commits. Bundle paths are relative to
`docs/research/assets/`; `c3` is `c3e6031.pretty.js`, `1b` is `1ba73cf.js`. Our files are read in the
working tree on branch `fix/motion-mode-bundle` at `6892961`; the uncommitted `src/sim/*` edits there belong
to another lane and none of the files this audit cites were changed by them, except `src/sim/defs_table.rs`,
where the cited keep-set lines were checked at both HEAD and working tree (same text). The shader's
"shader line" numbers quoted in older reports are a different assembly from mine; I expanded the physical
bundle strings at `c3:22209` and `c3:22213` into a temporary text and verified names and constants directly,
then removed the temporary files the same turn. Visual 1x visibility is carried forward from the linked
prior reports; no new capture was taken.

Method slip: I typed `sed -n` three times while trying to read long generated text; the shell guard refused
each call and I used `read` instead. No command ran and nothing was modified.

## Summary

| Row | Verdict |
|---|---|
| 31 | match, both CSS and code checked |
| 32 | values match; **stale citation** |
| 33 | values match; **stale citation** |
| 34 | match |
| 35 | accepted divergences accurate; **stale citation and stale hash** |
| 36 | match |
| 37 | match |
| 38 | match |
| 39 | **unrecorded mismatch**: giant eye Y-hash constant |
| 40 | match (ear approximation stated correctly) |
| 41 | value match; **stale citation** |
| 42 | value match; **stale citation** |
| 43 | match; **stale citation** |
| 44 | **unrecorded mismatch**: corpse alpha meat factor and raised-body gate |
| 45 | match |
| 46 | match; citation slightly short |
| 47 | match; citation omits trail geometry |
| 48 | match; citation one line short |
| 49 | match |
| 50 | match; **stale citation** |
| 51 | match, but the assertion claim is an **overclaim** |
| 52 | match |
| 53 | **stale citation and wrong claim**: sniper perch cited to the Ape brain and its hang pose |
| 54 | match |
| 55 | **status wrong**: flat face/10 px/0.8 joints are deliberate divergences, only one is in the row |
| 56 | documented divergence, numbers confirmed |
| 57 | documented divergence, numbers confirmed |

## 1. Chrome and silhouettes (31–35)

### 31 Midline, team labels, paused pill — match

Bundle `1b`: `#midline{border-left:2px dotted rgba(0,0,0,.22);left:50%;top:0;bottom:0;transform:translateX(-1px)}`,
`.team-label{...top:50px;border-radius:999px;transform:translateX(-50%)}`, `.team-label.left{left:25%}` /
`.right{left:75%}` (with a later closer variant), `#controls{right:14px;top:10px;gap:8px}`,
`#paused{background:#1f1f1f;border-radius:999px;font-size:11px;top:52px;...}` and `#paused.teams{top:86px}`.

Ours: `battle/chrome.rs:12-19` pins `MIDLINE_DOT 2`, `MIDLINE_PERIOD 4`, `MIDLINE_ALPHA 0.22`,
`TEAM_LABEL_Y 50`, `PAUSED_Y 52`, `PAUSED_TEAMS_Y 86`; `:74-92` draws one 2 px dot every 4 px;
`:95-122` puts pills at 25%/75% on y 50 with a 13 px radius; `:125-144` uses radius 999 and
fill `(0.12,0.12,0.12)`, which is `#1f1f1f` to rounding. `ui/theme.rs:99` has `ICON_BTN_Y 10`;
`ui/layout.rs:77-84` builds the shared right-edge strip at that y. `battle/view.rs:181-194, 225-242`
pins the dot pitch and the label line. No defect.

### 32 29 distinct SDF silhouettes — values match, citation stale

Ours `visuals/store.rs:17` has `BRUSHES = 29`, `:101-141` parses all 29 brushes. The distinctness claim is
tested in `visuals/tests/compose.rs:7-19` (`signature` set equals `comp` set), `:21-41` (18 body families,
10 bean brushes), and the area comparison in `visuals/tests/data.rs:100-107`. Row 32 cites
`visuals/store.rs:78-148`, which is the layer/parse plumbing, not the area or comp-key test. No numeric
error; the citation is stale.

Proposed Ours cell: `unit-geometry.json`, `visuals/store.rs:17,101-141`, `visuals/tests/compose.rs:7-41`, `visuals/tests/data.rs:100-107,153-...`.

### 33 Pose silhouettes — values match, citation stale

Bundle `c3:22213` resolves the branch from continuous `pose`/`v_pose` inside the shader. Ours
`sim/pose.rs:69-95` maps the eight coarse ids, `battle/field.rs:144` publishes `pose`/`variant`, and
`battle/field_unit_tests.rs:107-143` drives each id and asserts the drawn geometry changes. Row 33 cites
`field_unit_tests.rs:88`, which is not that test. No numeric error; citation stale.

Proposed Ours cell: `sim/pose.rs:69-95`, `battle/field.rs:144`, `battle/field_unit_tests.rs:107-143`.

### 34 Beast and undead eyes — match

Every one of the 22 unit brushes in `assets/data/unit-geometry.json` has at least one `eye*` layer (counts
1–3; the seven terrain brushes have none, as expected). The bundle's beast functions branch on `undead`
for milky whites and omit the pupil (shader text at `boarBean`, `ratBean`, `alligatorBean`, `cavalryBean`,
`apeBean`, `frogBean`). Ours gates those layers at `visuals/draw.rs:114-118`, mirrors the living boar's
undead pupil radius `0.06075` against `0.10935` at `:37-43`, and handles the Giant's undead pupil and disc
in `visuals/giant_eye.rs:88-114`. Match.

### 35 Risen body extras — accepted divergences accurate, two stale facts

Bundle `c3:22213`: rib constants for Boar/Rat/Alligator/Cheetah, rot for Giant/Frog/bean, the Giant tapered
arm, `undead`-only gating, cage under the separate `skeletal` bit, and `He(..., !0)` at `c3:5741-5786`.
Ours `tools/geom/undead.ts:99-120`, `tools/geom/ribs.ts:54-74`, `tools/geom/gen.ts:110-114`,
`visuals/draw.rs:98-118`, `visuals/tests/risen_arms.rs:88-137` match the constants and the reach as the
row describes: kept bodies are animals/blobs (`sim/raise_defs.rs:18`), so raised Boar and Rat draw stripes;
humanoids take the Zombie template and its own shape arms; Giant and Frog remain transcription-only.

Two row facts are stale:

1. `defs_table.rs:70-85` is `melee_reach_extra_for` and `eye_shot_for`, not the keep set. The keep set lives
   at `src/sim/raise_defs.rs:18-42` and is re-exported at `defs_table.rs:79`. (`src/visuals/tests/raise_body_tests.rs`
   is correctly named.)
2. "regeneration reproduced the committed JSON at hash `483e0b42`" was true at `docs/reports/2026-12-15-boots.md:44`,
   but the committed file has since changed in the katana commits (`git log -- assets/data/unit-geometry.json`).
   Current SHA-256 is `3055eadb87a55032…` at both HEAD and `origin/main`, not `483e0b42…`.

Proposed replacements: cite `sim/raise_defs.rs:18-42`; replace the hash sentence with
"Regeneration is reproducible; the committed JSON now hashes `3055eadb87a5…` (was `483e0b42…` before the
katana geometry landings), with budgets and pins intact." No failing assertion is warranted for the
extras themselves.

## 2. Unit motion, eyes and effects (36–51)

### 36 Walking legs — match

Shader foot curve at expanded line 669: `u = fract(ph/6.28318); if u<0.5 return (1-4u,0); w=(u-0.5)*2;
return (-1+2*smoothstep(0,1,w), sin(pi*w))`. Ours `visuals/walk.rs:25-33` is the same expression,
`:41-49` applies it at the unit's own phase with `amp`, and the tapered beast limb is `visuals/legs.rs:88-124`.
Crouch/gallop tuck and the Ape elbow are not drawn; the row says so. Match.

### 37 Sway spring — match

`c3:26178-26198`: hit kick `9*1.5`, `swayV -= 0.045*(vx-lastVx)`, spring target
`sin(2*Kt)*Wt*0.12`, stiffness 90, damping 6, clamp ±0.9; `Ge` at `c3:25163-25168` is at most 8
sub-steps of at most 1/120 s. Ours `sim/sway.rs:34-54,57-104` transcribes all of it and documents the
gait-target adaptation (`STRIDE_RADII 3`, speed/walk-speed amplitude). Match.

### 38 Giant chomp — match

Shader lines 2769-2772: `eat = lift-2`, `eating = smoothstep(0,0.2,eat)`,
`chomp = eat>0.2 ? abs(sin((eat-0.2)*PI*4/0.8)) : 0`, `gape = eating*(1-0.45*chomp)`; maw at
`(0.18, 0.5+0.12*gape)` with radii `(0.3+0.04*gape, 0.09+0.22*gape)`. Ours
`visuals/giant.rs:29-43,69-103` matches, including ten teeth and the `mix((0.3,-2.22),(0.62,-2.45),eating)`
face slide. Match.

### 39 Giant eye dart — unrecorded mismatch

Shader line 2714-2721:

```
vec2 from = vec2(fract(sin((k-1.0)*12.9898 + s*78.2)*43758.5),
                 fract(sin((k-1.0)*39.346 + s*11.1)*24634.6)) - 0.5;
vec2 to   = vec2(fract(sin(k*12.9898 + s*78.2)*43758.5),
                 fract(sin(k*39.346 + s*11.1)*24634.6)) - 0.5;
```

The Y hash multiplier is **24634.6**. Ours `visuals/giant_eye.rs:47-50` defines one `hash()` with
**43758.5** and uses it for both axes at `:62-69`. Every Giant's vertical dart therefore samples a
different sequence from the bundle; only the X sequence agrees. Row 39 claims "beat, snap, undead pupil"
match and does not record this.

Reachable: any live Giant (brush 19), on every dart beat; `dart_seed` is published in `Snapshot::motion`.
Behavioural size: pupil Y offset is `±EYE_DART_Y = ±0.16` face units, times `GIANT_HEAD 1.25` and the body
radius, so about ±1.7 px at radius 8.63 and ±3.8 px at the Giant's own radius 19. The direction and timing
still match; the destination on the Y axis does not.

Proposed row 39 text: `... | beat, snap and undead pupil match; the X hash uses 43758.5 and the Y hash 24634.6 as in c3:2299-2306, so the vertical dart destination follows the bundle's sequence |`.

Failing assertion (for the owning lane, not applied here): in `visuals/` tests, recompute `from`/`to` with
the two distinct bundle constants and assert `eye_dart(seed, t).1` equals that Y sequence at several seeded
times; the current single-constant `hash()` fails those cases.

### 40 Ear flop and gut jiggle — match

Shader line 2786-2788 is `jiggle = GUT_JIGGLE*sin(2*walk.x-0.6)*min(walk.y,1)` with gut centre
`(0.18-0.06*sway, -1.0+0.05*jiggle)` and radii `(0.92*(1+0.5j), 0.56*(1-j))`; ours
`visuals/motion.rs:186-195` is the same pair. Ear tips are per-body: Boar `-0.16 - EAR_FLOP*sway` and
`-0.72 + 0.4*EAR_FLOP*abs(sway)` (shader 1311), Rat `0.42 - 0.5*EAR_FLOP*sway` (1402); ours uses one
rigid shift `(-0.5*EAR_FLOP*sway, 0.2*EAR_FLOP*abs(sway))` at `:175-185`, which the row correctly calls an
approximation. Match.

### 41 Draw scale from radius — value match, stale citation

`c3:22209` has `UNIT_EXTENT = vec2(3.0,2.0)` and `BEAN_LIFT 1.345`; `c3:27693` writes
`d[+3] = 3*y*M*D` (half-width) and `d[+4] = 2*y*z`; the vertex shader at `c3:22207` doubles it via
`a_corner ∈ [-1,1]`. Ours `battle/field.rs:197-200` uses `quad = 6.0*radius`. Row 41 cites
`battle/field.rs:132`, which is the end of the projectile loop; the live line is `:200`. Citation stale.

### 42 Body colour per unit — value match, stale citation

Bundle `c3:15788` holds `look.color` per unit; `c3:27680` takes `t.color[s]` for the corpse. Ours
`battle/field.rs:141` is `flashed_tint(u.color, e.flash_of(i))` and `:186` passes it as `skin`;
team only appears in the midline and labels (`battle/view.rs:55-71`). Row 42 cites `battle/field.rs:79`,
which is the projectile streak size. Citation stale.

### 43 Wounded units keep size — match, stale citation

`c3:27693-27694` has no health term in the quad; ours `battle/field.rs:197-200` has none either, and the
flash is a tint only (`visuals/draw.rs:16-39`). Row 43 cites `battle/field.rs:132`; live line `:200`.
Citation stale.

### 44 Falling corpse 0–1.1 s — unrecorded mismatch

Bundle `writeBody` (`c3:27603-27707`) does draw for `h < 1.1` and fades over 0.75 + 0.35 s, which ours
matches at `battle/effects/mod.rs:52-59` and `battle/effects/body.rs:161-164`. Two parts of the same
bundle block are missing from ours and from row 44:

1. `c3:27634-27636`: `C = (1 - max(0,(e-0.75)/0.35)) * (0.3 + 0.7*H)` where
   `H = min(1, meat[s]/(c.y*y))` and `meat` is decremented as ants feed (`c3:13959`). Ours
   `body::fade` applies only the first factor; `battle/effects/pool.rs:98-122` has no meat field, and our
   sim records only a boolean `corpse.eaten` (`src/sim/ant.rs:69`, `battle_tests_haulers.rs:108-130`).
   Reachable when colony haulers feed a corpse inside its 1.1 s window. Size: at age 0.9 ours is
   0.571 alpha; with `H = 0` the bundle is 0.171, a 0.4 alpha difference.
2. `c3:27206`: `v = 0 === d.raised[s] && (h < Zt || m)` gates `writeBody`; ours emits a death pop for
   every unit that stops being alive (`battle/effects/spawn.rs:106-132`) with no raised flag. A risen unit
   that later dies therefore draws its own base silhouette as a corpse here, where the bundle suppresses
   the body for that slot. Our sim does carry `corpse.raised` (`necromancer_raise.rs:153`) but the death
   pop does not read it. Size: one full silhouette for the body's 1.1 s window; reachable after a raise.

Proposed row 44 text: keep the 0.75 s / 0.35 s timing and add
"Bundle also scales the fade by `(0.3+0.7*H)` on remaining corpse meat and skips `writeBody` for a raised
slot (`c3:27634-27636`, `:27206`); ours has neither, so a partly eaten corpse stays up to 0.4 alpha too
bright late in the fade and a risen unit that dies draws its base body for 1.1 s."

Failing assertions (for the owning lane): drive `body::fade` with a meat fraction and assert the
`(0.3+0.7H)` product; drive `spawn::deaths` on a unit whose `corpse.raised` is true and assert no pop
body is painted.

### 45 Death ghost sprite — match

`c3:27198-27246` gives delay 0.35, span 1.2 (fade complete at 1.55 s), rise `10*size*w^1.6`, sway
`sin(5y+s)*size*0.4*min(1,3w)`, fade-in 0.18, fade from `w=0.55`, quad `2x*(0.75+0.25M)`, tilt
`0.12*cos(A)`, shape id + 64 when hatless. Ours `battle/effects/mod.rs:61-97` and
`battle/effects/ghost.rs:36-141` transcribe all of it, including the wavy hem, highlight, hollow eyes and
`headgear::Hat::of_kind`. Match.

### 46 Corpse and ghost colour — match, citation short

Shader ghost branch: `mix(vec3(0.97,0.98,1.0), v_color.rgb, 0.28)` at overall alpha 0.85. Bundle
`c3:27238` writes `d.color[s]` on the ghost and `c3:27680` takes `t.color[s]` for the body. Ours
`ghost.rs:112-117` applies the same mix, `battle/effects/draw.rs:137-157` paints both with `pop.color`,
and `spawn.rs:135-142` sources it from `BRUSHES[def].color`. Row 46 cites `draw.rs:132-151`; the paint
function is `:137-157`, with the ghost draw at `:154-155` just outside. Citation should be `:137-157`.

### 47 Puff sub-quad geometry — match, citation omits trail

Bundle `writeLandingDust` `c3:27818-27837` (6 quads), `writeExitSpray` `:27839-27862` (6 quads),
`writeSmokeTrail` `:27106-27134` (up to 16, spacing 2.5). Ours `puffs.rs:85-107`, `:116-149`, `:157-184`
transcribe each, including the double-precision hash at `:135-137`. Row 47 cites `puffs.rs:32-127`,
which stops inside `spray` and excludes the entire trail writer. Citation should be `:37-48,85-184`.

### 48 Puff primitive (Smoke sprite) — match, citation one line short

Bundle `c3:25013` names `Smoke`; the sprite is `d = length(v_local)+0.08*sin(5*atan+6*phase)`,
`a = (1-smoothstep(0.35,1,d))*alpha`. Ours `puffs.rs:45-71` pins `LUMP 0.08`, `LOBES 5`, `PHASE_RATE 6`,
`EDGE_IN 0.35` and the half-alpha contour `0.675`; `battle/effects/draw.rs:118-134` samples it with
`PUFF_STEPS = 40`. Row 48 cites `draw.rs:117-132`; the step constant is at `:134`. Citation should be
`:118-134`.

### 49 No spawn dust — match

Bundle `spawnUnit` at `c3:6895-6942` ends with `l.init(...)`, `gridDirty`, `return i`; no `puffs.add`.
Ours `battle/effects/tests.rs:133` asserts a spawned unit raises no puff, and the sim's dust ring is only
read by `dust::from_sim` (`state.rs:115`). Earlier invention gone. Match.

### 50 Hit flash — match, stale citation

Bundle `c3:6158` is `flash -= dt/0.12`, `c3:11004` sets 1 on a clean hit and 0.4 on a blocked one, and
the shader brightens only fills above luminance 0.28. Ours `effects/mod.rs:50-51`,
`state.rs:103-105`, `spawn.rs:144-154`, `draw.rs:16-39` match, with `flash_mix = flash*1.6` clamped.
Row 50 cites `state.rs:95-97`, which is the `dt` computation; the decay is at `:103-105`. Citation stale.

### 51 No shake/frost/impact marks — match, assertion claim overclaimed

The bundle has no camera shake or impact-mark ring. The only `shake` in the whole bundle is
`0.025*sin(u_time*50)*smoothstep(0.85,1,pose.w)` added to an archer's held weapon angle (expanded shader
line 1088-1089), not a field offset; `frost` appears only as the word "frosty" in the ice frag at
`c3:22224`. Ours has no corresponding effect. But row 51's Ours cell "`battle/view.rs` asserts it" is too
strong: `battle/view.rs:267-278` asserts that a fresh battle paints zero particles, not that shake, frost
or impact marks are absent, and there is no assertion on a field offset as such. The field has no offset
code to regress; the test is a debris guard, not an absence proof for all three inventions.

Proposed row 51 text: `| 51 | No shake/frost/impact marks | match | battle/view.rs:263-278 (fresh battle paints no debris); no offset code in battle/field.rs | none (only an archer's 0.025 weapon vibration, c3:22213 expanded line 1088) | the three old inventions stayed removed; the test guards debris only, not shake or frost |`

## 3. Terrain and shading (52–57)

### 52 Terrain solids and friction gate — match

`c3:12019-12026` is `frozenAt`: `n.hp[c] > 0 && this.level[c] >= f` (with `f` the wet threshold). Ours
`sim/terrain_ice_field.rs:184-189` is the same `hp_at(p) > 0 && water.depth_at(p) >= WET_LEVEL`, and
`sim/terrain_hazards.rs:122-134` uses it for the slip pass, skipping airborne bodies and afloat peels.
Solid push, wake speed 12, wake cap 0.12 and `max(3, 0.6*r)` at `:58-108, 146-168` match the cited
`c3:11099`, `:18086-18143`, `:12019-12026`, `:28039-28047`. No defect found in the row's claims.

### 53 Tree sniper perch — stale bundle citation and wrong pose claim

Row 53 cites `c3:17806-17811`, but those are the **Ape** brain's `at()`: `perch-1`, tree check, and
`f = u.x[n] + 30*h`, `m = u.y[n] + 1` at `:17817-17818`. The Sniper brain is at `c3:20515-20641`, where
the anchor is `o = u.x[e]`, `c = u.y[e] + 1` at `:20528-20529` with no 30 px offset. Ours mirrors both
brains in `sim/stance_perch.rs:30-46` (`APE offset 30, climb 0.9 s, release 110`; `SNIPER offset 0,
climb 1.1 s, release 100`) and `:56-60`.

The row's "climb and hang pose 5" is not the Sniper. `sim/pose.rs:91` assigns `POSE_HANG` (5) to the
**Ape** only while it holds a tree; `:92` assigns `POSE_PRONE` (4) to the Sniper. A perched Sniper draws
the prone silhouette, not the hang one. `sim/pose.rs:90` (the cited line) is the Roman arm. Both the
citation and the pose claim need correcting.

Proposed row 53 text: `| 53 | Tree sniper perch | match | sim/stance_perch.rs:30-46,56-60, sim/pose.rs:92 | c3:20515-20641 (sniper anchor x, y+1, no 30 px offset); c3:17806-17823 is the Ape brain | Sniper climbs a live tree at 1.1 s, anchors on the trunk, and draws the prone pose 4; hang pose 5 is Ape-only (sim/pose.rs:91) |`

### 54 Perch canopy cutaway — match

`c3:22213` defines `PERCH_HEIGHT 26`, `PERCH_LEAF_BOTTOM 18`, `PERCH_LEAF_TOP 32.5`, `PERCH_LEAF_R 3.5`
and `APE_HANG_LEAF 2.45`. Ours `battle/perch.rs:20-32,58-79` transcribes them, `:82-114` samples the
scalloped cut a pixel per row, and `battle/canopy_front.rs:28-100` draws one even-odd front-canopy fill per
tree after the whole unit pass (`battle/field.rs:221`), inking the leaf edge last. The y-sort difference is
documented in `canopy_front.rs:10-13`. Match. Citation `canopy_front.rs:27-94` stops just before the edge
stroke at `:95-98`; widen to `:27-100`.

### 55 Wall shading — status wrong, deliberate divergences under-recorded

Bundle `walls.frag` at `c3:22228`: `WALL_HEIGHT 7`, `FACE_STEPS 6`, `SHADOW 0.144`, `TOP_LIGHT 1.21`,
`FACE_DARK 0.68`, `FOOT_DARK 0.82`, `BLOCK 13`, `FLAG 18`, `MORTAR 0.8`, `FLAG_JOINT 0.92`,
`STONE_TONE 0.05`. Crucially the face is a **ramp**:
`face = u_fill*FACE_DARK*mix(1.0, FOOT_DARK, depth/WALL_HEIGHT)*(1+STONE_TONE*(block*2-1))`
(line 154).

Ours `battle/terrain_wall.rs:29-52` matches `TOP_LIGHT`, `FACE_DARK`, `SHADOW`, `BLOCK`, `FLAG`, `MORTAR`
(`terrain_wall_courses.rs:17`), and `CRACK 11`/`CRACK_MOST 0.5`. Three differences are present but only one
is in row 55's delta:

- Face: one flat `WALL_FILL*FACE_DARK` fill (`:86-118`) with no `FOOT_DARK` ramp and no `STONE_TONE`;
  row 55 records "flat face vs ramp". The ramp is 18% darker at the foot over 7 px, which at a fill of
  ~0.4 is roughly 18 eight-bit levels; a `FillGradient` is used elsewhere in the repo, so this is a
  fixable mismatch, not a hard shader limit.
- `WALL_FACE_PX = 10` (`:33-36`) against the bundle's 7 px. Decided in
  `docs/reports/2026-12-13-terrain-stamps.md:23` and `2026-12-13-wall-ground.md:13`, but absent from the
  PARITY row.
- `FLAG_JOINT = 0.8` (`:50-52`) against the bundle's `0.92`. Decided in
  `docs/reports/2026-12-13-terrain-stamps.md:27`, also absent from the PARITY row. Joint colour is 20%
  darker instead of 8%.

Because the row admits a face difference while labelled `match`, its status should be `differs` (accepted
by rule for the depth and joint decisions, open for the ramp if exact colour is wanted).

Proposed row 55 text: `| 55 | Wall shading | differs | battle/terrain_wall.rs:29-52,68-150, terrain_wall_courses.rs:16-99 | c3:22228 (WALL_HEIGHT 7, FOOT_DARK 0.82, FLAG_JOINT 0.92) | top/face/courses and all other constants match. Three deliberate divergences: face deepened 7 -> 10 px so three courses read at stamp size (2026-12-13-terrain-stamps.md:23), FLAG_JOINT lowered 0.92 -> 0.8 so flagstones show (:27), and the face's FOOT_DARK 0.82 ramp plus STONE_TONE are one flat face fill; the first two are recorded in reports but not in this row, and the third is a fixable colour-ramp gap |`

Bucket entry: `| 55 | differs | accepted by the rule for face depth and joint contrast; face ramp open | ... |`.

### 56 Water shading and ripples — documented divergence, numbers confirmed

The row's accepted-by-rule claim matches `docs/reports/2026-12-15-water-shading-audit.md` and
`2026-12-15-water-rim.md`. Spot checks: `c3:22220` has the static three-sine wobble and alpha `m.r*0.92`;
ours `battle/terrain_water.rs:26-46` has no `WOBBLE_DRIFT` any more, so the audit's one fixable mismatch is
gone. Rim numbers in the row (centres 0.175/0.525/0.875/1.225 px, alphas 0.766/0.547/0.253/0.034, drop
0.574/0.410/0.190/0.026) are exactly the table in `water-rim.md:18-21` and the shader's 1.4 px smoothstep.
The remaining banded fields, 107.8/78.0 px wave lines and motion-only peel differences are accurately
stated. No change needed.

### 57 Ice shading — documented divergence, numbers confirmed

`c3:22224` has land `(0.87,0.94,0.98)`, lake `(0.66,0.84,0.94)`, sheen
`0.35*smoothstep(0.55,0.9, sin((x-0.6y)*0.045)*sin((0.4x+y)*0.013))`, and a 1.6 px rim at 0.75.
Ours `battle/terrain_ice.rs:58-120`, `terrain_ice_rim.rs:13-68`, `terrain_ice_sheen.rs:14-72` transcribe
the fields and band them. Rim offsets 0.2/0.6/1.0/1.4 px at alphas 0.718/0.513/0.237/0.032 match
`docs/reports/2026-12-15-ice-rim.md:6-8`. The crossed-sine sheen's 8 px bands and the gradient trial's
failure are confirmed by `docs/reports/2026-12-15-ice-sheen-gradient.md:5-45`. Row 57 is accurate.

## 4. Recommended order

1. Fix row 39's Y hash in `visuals/giant_eye.rs` (small, visible on any Giant).
2. Decide rows 44's meat factor and raised-slot gate: publish a meat fraction on the death pop or record
   the divergence.
3. Decide row 55's face ramp: add a vertical `FillGradient` or accept and record it as a third deliberate
   divergence.
4. Correct the stale citations in rows 32, 33, 35, 41, 42, 43, 46, 47, 48, 50, 53, 54 and the overclaim
   in row 51.
5. Rows 31, 34, 36, 37, 38, 40, 45, 49, 52, 54, 56 and 57 need no text change beyond the widening noted.
