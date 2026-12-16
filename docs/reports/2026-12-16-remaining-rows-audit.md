# 2026-12-16 — rows 81–86, 89–92, 94, 96–124: remaining claims audit

Read-only. No source edits, no captures, no `cargo`/build, no commits or pushes. Only this report was
written. Bundle paths are relative to `docs/research/assets/`; `c3` is `c3e6031.pretty.js`, `1b` is
`1ba73cf.js`, `m527` is `module527.txt`. Source was read in the working tree at `6892961` (the same
uncommitted `src/sim/*` edits the prior audit named are present; none of the files this report cites
were among them). The shader strings at `c3:22209`/`22213`/`22228` are single lines of 18 k/207 k/
7 k chars; they were queried with `rg -o` context extraction, not dumped, and no temporary file was
written.

Method slip: several shell calls used `cd docs/research/assets` (or an absolute workdir) to scope the
bundle queries, where the rule says not to prefix a command with `cd` into the session's own directory.
No `grep`, `find`, `sed -n`, `python3`, `sleep` or background shell was used. No source file changed.

The row table ends at **121**; rows 122–124 named in the brief do not exist, so they could not be
audited.

## Verdict summary

| Row | Verdict |
|---|---|
| 81 | match — verified |
| 82 | match — caveat: 16.7 ms bound is in an `#[ignore]`d bench |
| 83 | match — verified |
| 84 | documented divergence; bucket accurate; citations valid |
| 85 | documented divergence; bucket accurate; citations valid |
| 86 | documented divergence; bucket accurate; citations valid |
| 89 | match — verified |
| 90 | match; theme citation off by one |
| 91 | documented divergence; bucket accurate; **section 4 note is stale** |
| 92 | values match; **overclaim** (no ground==sky assertion) + stale citation |
| 94 | values match; **all three citations stale/past EOF** |
| 96 | **stale bundle and source citations**; duplicate of row 100; wrong symbol name |
| 97 | **unrecorded mismatch + status wrong**: bundle sorts heaviest-first, ours first-appearance |
| 98 | **stale citations** (both point at unrelated lines) |
| 99 | **two unrecorded visual mismatches** (border colour, absent arrow) + stale citations |
| 100 | duplicate of 96; **stale citations**; wrong symbol name |
| 101 | documented divergence; bucket accurate; citations valid |
| 102 | invented accurate; **stale citations** past EOF |
| 103 | missing accurate; no defect |
| 104 | match; theme citation off by seven lines |
| 105 | match — verified |
| 106 | match — verified |
| 107 | match; implementation nuance unrecorded (`grow`, not `margin-left:auto`) |
| 108 | match; **1 px margin mismatch** unrecorded (ours −3, bundle −2) |
| 109 | differs/deliberate accurate; **stale citation + wrong anchor claim** |
| 112 | documented divergence accurate; **stale citation** |
| 113 | invented accurate |
| 114 | invented accurate |
| 115 | invented accurate; citation two lines early |
| 116 | invented accurate |
| 117 | documented divergence accurate; **stale file citation** |
| 118 | match; citation one line short of the tip wedge |
| 119 | documented divergence accurate; bundle quote verified |
| 120 | documented divergence accurate; citations valid |
| 121 | documented divergence; bucket accurate; citations valid |

Counts: 23 rows in scope with no defect; 3 with a real behavioural/status defect (97, 99, 108);
11 with stale or wrong citations (92, 94, 96, 98, 100, 102, 109, 112, 117, plus minor 90, 104, 107,
115, 118); 1 duplicate pair (96/100).

---

## 1. Genuine mismatches and wrong status

### 97 Editor counts pill — unrecorded mismatch, status wrong

**Claim** (PARITY:123): `match`, "per-brush, sorted heaviest-first, hidden when empty (`chrome.rs:25-28`
`if s.has_units()`); count equals sim spawn (`count.rs:106-122`)"; bundle side `1b` counts pill.

**Bundle evidence.** The `UnitCounts` component in `1b` (line 3, the component with
`props:{count,toolbar,kit}`) builds `order` by:
`l.sort((function(a,b){var e,r;return t.shown[b]-t.shown[a]||(null!==(e=n.get(a))?e:1/0)-(null!==(r=n.get(b))?r:1/0)||a-b}))`
— descending live count, ties by the brush's first-seen index, then brush id.

**Ours.** `src/editor/count.rs:62-79` `drawing_unit_counts` accumulates in stroke order and says
"in first-appearance order ... **No sort by count**". `src/battle/hud/counts.rs:5-26` says the same and
sorts by `at` (first unit's index) then brush id; lines 6-8 record why: "Sorting by count swapped two
rows mid-battle whenever their numbers crossed". `src/battle/hud/panel.rs:27-54` renders the supplied
slice unchanged — no sort. `editor/chrome.rs:41-42` passes that slice to `counts_panel_with`.

**Both values.** Bundle: `(count DESC, first-seen index, brush id)`. Ours: `(first-seen index, brush id)`
with count playing no part.

**Branch and size.** Reachable in any drawing with two brushes whose live counts differ — e.g. brush 8
with 3 units drawn before brush 0 with 12 units: reference renders `0 12` then `8 3`, ours renders
`8 3` then `0 12`. Cosmetic ordering of rows in the counts pill; no number or spawn changes. It is a
deliberate design choice in our code, so it belongs in the record, not under `match`.

**Citations also wrong.** `editor/chrome.rs:25-28` is a comment about the paused pill/hint; `has_units()`
is at `:41`. `count.rs:106-122` is the tail of the tests; the equality assertion is at `:100-117`.

**Proposed replacement row:**

```
| 97 | Editor counts pill | differs | `editor/count.rs:62-79`, `battle/hud/counts.rs:5-26`, `editor/chrome.rs:41-42`, `editor/editor_counts_tests.rs:61-84` | `1b` UnitCounts: `l.sort((a,b)=>shown[b]-shown[a] || order[a]-order[b] || a-b)` | per-brush, **first-appearance order then brush id** in both editor and battle panels; hidden when empty (`chrome.rs:41` `if s.has_units()`); count equals sim spawn (`count.rs:100-117`, `terrain_preview_tests.rs:8-27`). The reference sorts heaviest-first; ours keeps a fixed order so rows do not swap mid-battle (`battle/hud/counts.rs:5-10`). |
```

Section 3 needs a new `deliberate addition`/`accepted divergence` bucket entry for row 97, and section 1
counts become match 92 / differs 25 (25 differs+missing → 15 accepted divergence, 7 accepted by rule,
4 deliberate additions if bucketed as deliberate).

**Failing assertion to add** (pins first-appearance order; fails if anyone "fixes" it to count order):

```rust
#[test]
fn rows_keep_first_appearance_order_when_counts_cross() {
    // brush 8 drawn first with 3 units, brush 0 drawn second with 12
    let d = drawing { strokes: vec![stroke(8, 20.0, 60.0), stroke(0, 12.0, 400.0)] };
    let rows = editor::drawing_unit_counts(&d);
    assert_eq!(rows.iter().map(|(b, _)| *b).collect::<Vec<_>>(), vec![8, 0]);
    assert!(rows[1].1 > rows[0].1, "fixture must have a heavier later brush");
}
```

### 99 Chip hover tooltip — two unrecorded visual mismatches + stale citations

**Claim** (PARITY:125): `match`, "name plus digit for slots 1..9 (`palette.rs:166-171`), white tool-tip,
1 px `#e7e7e7` border, 8 px rotated arrow, digit in muted ink; takes no pointer (`palette.rs:300-325`)";

**Bundle evidence** (`1b`, CSS): `.tool-tip{background:#fff;border:1px solid var(--line);border-radius:8px;
...;pointer-events:none;...}` with `--line:#e7e7e7`; and
`.tool-tip:after{...bottom:-5px;content:"";height:8px;...transform:translateX(-50%) rotate(45deg);width:8px}`
— an 8×8 rotated arrow. `kbd{color:var(--muted);...}`.

**Ours** (`src/ui/palette/tooltip.rs:9-70`): name + digit for slots 1..9 at `:18-22`, white fill `:51`,
`border(1.0, line)` with `line = p.hairline` `:30`, digit in `p.ink_muted` `:64`, `radius(8.0)` is the
**corner radius**, not an arrow. There is no arrow element anywhere in `src/ui/` (only the unrelated
history glyph and `result_copy::ARROW`). Light `hairline = "#dddddd"` (`src/ui/theme/palette.rs:37`),
dark `#2f3238` (`:90`). "Takes no pointer" is pinned at `tooltip.rs:111-124`.

**Both values.** Border: reference `#e7e7e7`, ours `#dddddd` (light) / `#2f3238` (dark), 10–30 levels
apart. Arrow: reference 8×8 rotated pseudo-element, ours absent. Both are sub-element visual details,
visible only at 1x hover, but the row explicitly asserts both.

**Citations.** `palette.rs` is 78 lines; `:161-220`, `:166-171` and `:300-325` all point past EOF. The
tooltip moved to `ui/palette/tooltip.rs:9-70` with tests at `:79-154`. Section 4 line 198 carries the
same stale citations.

**Proposed replacement row:**

```
| 99 | Chip hover tooltip | differs | `ui/palette/tooltip.rs:9-70`, `:79-154` | `1b` `.tool-tip`, `.tool-tip:after`, `--line:#e7e7e7` | name plus digit for slots 1..9, white fill, 1 px `hairline` border (ours `#dddddd` light / `#2f3238` dark, reference `#e7e7e7`), 8 px corner radius, digit in muted ink, takes no pointer; the reference's 8×8 rotated `:after` arrow is not drawn in ours. |
```

Bucket: add row 99 as `deliberate addition`/`accepted divergence` in section 3; counts become match
92 / differs 25.

**Failing assertions** (to pin the gaps rather than hide them):

```rust
// border: fails today, light hairline is #dddddd
assert_eq!(hex::HAIRLINE, "#e7e7e7");
// arrow: fails today — no such element is rendered
assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("tool-tip-arrow")));
```

### 108 Result team row icon margins — 1 px mismatch unrecorded

**Claim** (PARITY:134): "a 28x22 slot with -4/-2 px margins holds a 20x20 canvas ... matching the
reference's empty span"; bundle CSS `.report-unit .unit-icon{...margin:-2px -4px...}`.

**Ours** (`src/ui/result_teams.rs:101-114`): slot `size(28,22)`, `mt(-3.0)`, `mb(-3.0)`, `ml(-4.0)`,
`mr(-4.0)`, canvas 20×20 at `(4,2)`. Horizontal −4 matches; vertical is −3, not the reference's −2.

**Size.** 1 px vertical placement of the 20×20 icon inside its 28×22 slot; cosmetic, visible at 1x.
Not recorded anywhere. Bundle citation and the empty-Total-row claim are correct.

**Failing assertion:** `assert_eq!(icon.margin_top, -2.0)` (fails today at −3).

---

## 2. Stale or wrong citations (behaviour itself correct)

- **92** (PARITY:118): claim "ground colour is asserted equal to the sky (`ground.rs:132-136`)".
  `ground.rs` is 135 lines; `:132-136` is the closing brace of `terrain_colors()` and a
  `#[cfg(test)] mod contact_shadow_tests;` declaration — no assertion exists. The only sky test is
  `contact_shadow_tests.rs:33-43`, which checks shadow contrast, not equality. Values do match
  (`GROUND_COLOR = (1,1,1)` at `ground.rs:20`, `SKY_COLOR = (1,1,1)` at `backdrop.rs:12`), but the test
  claim is an overclaim. Fix: cite `ground.rs:20,55` and drop the assertion claim, or add
  `assert_eq!(GROUND_COLOR, backdrop::SKY_COLOR)` (passes).
- **94** (PARITY:120): all three citations wrong. `terrain_layer.rs:72` is ice bridging and `:85-91`
  ice cap comments; the prop-footprint rule is at `:136-142`, `prop_scale` (mine `12*radius`, else
  `6*radius`) at `terrain_layer_props.rs:26-32`. `terrain_layer_tests.rs` is 136 lines, so `:170-183`
  is past EOF; the wall-aspect assertion is at `terrain_layer_tests.rs:115-135` and
  `terrain_layer_footprint_tests.rs:108-122`. Bundle `MINE_HALF = 18.9`, `MINE_SIZE = 9.45` verified
  (`c3:22209`), so the 37.8 px quad and 2.5:1 wall claims hold.
- **96** (PARITY:122): bundle `c3:6959-6969` is `eraseCircle()` (the field sweep used by row 74), not
  stamping or counting; the bundle's stamp rule is at `c3:8800-8858`. Ours `canvas.rs:201-226` is the
  Tree canopy and unknown-brush fallback; the upper-bound comment is at `:249-254` and the count test
  at `:295-321`. `:230-315` is the count tests' tail, while the bench with 0.58/1.68/17.7 ms is the
  `#[ignore]`d `canvas_bench` at `:323-410`. `spawn::stroke_area` does not exist; the symbol is
  `stroke_area_clamped` (`spawn.rs:33`). This row is also a near-duplicate of row 100 (see §3).
- **98** (PARITY:124): `editor/mod.rs:232-233` is the canvas element; the paused pill is at `:254-255`.
  `battle/chrome.rs:23` is not `PAUSED_Y`; it is defined at `:18`. Test exists at
  `editor_counts_tests.rs:72-84`.
- **100** (PARITY:126): `canvas.rs:294` is the `#[test]` attribute (body at `:295-321`); `:149-200`
  covers only part of `draw_stroke`. Same wrong `spawn::stroke_area` symbol as row 96. The 31041-unit
  figure is a recorded bench print, not an assertion.
- **102** (PARITY:128): `palette.rs` is 78 lines; `:92-96` and `:250-268` are past EOF. Drag logic is in
  `ui/palette/drag.rs:9-27`, with the chip-vs-strip distinction at `palette.rs:51-54`; the bundle side
  ("none, reference toolbar is fixed") and the invented/kept-by-user bucket are accurate.
- **109** (PARITY:135): `editor/chrome.rs:32-74` is the chrome layer's top section; `start_rect` and
  `start_button` are at `:71-110`. The prose claim "reuses the battle's `START_W/H/BOTTOM`" is wrong:
  `start_rect` imports only `START_W`/`START_H` (`:72`) and positions against the placed palette with
  `START_PANEL_GAP = 16` (`:57,74-80`), flipping below the panel when the above slot would hit the hint
  strip. `START_BOTTOM` is never read. Verdict stays differs/deliberate; both the citation and the anchor
  sentence need correction.
- **112** (PARITY:138): `ui/chip/terrain_props.rs:55-57` is the banana peel's stem; the barrel hazard
  diamond is at `:99-101`. Behaviour and accepted-divergence bucket correct.
- **117** (PARITY:143): `tools/geom/layers.ts` has no forearm or `arm` token (176 lines). The arm op is
  `tools/geom/shapes.ts:94` and its rifle call sites are `:176-177` and `:202-203`. Deliberate-addition
  bucket correct.
- **Minor, no behavioural impact:** 90 cites `ui/theme.rs:40-42` for a hint size that is at `:39`
  (`HINT_Y 46` at `:40`, correct); 104 cites `ui/theme.rs:140-142` for constants now at `:147-150`;
  107 cites `result_teams.rs:132-137` (the counts text) while the right-edge behaviour comes from
  `.grow(1.0)` on the name at `:125` and `gap(8.0)` at `:119` — CSS `margin-left:auto` is the bundle
  side, ours achieves the same with flex grow, which the row does not record; 115 cites
  `battle/chrome.rs:176-210` while `step_button` starts at `:181`; 118 cites `shapes.ts:321-328` while
  the tip wedge is at `:329`.

---

## 3. Duplicate rows 96 and 100

Both rows describe the same feature (the editor preview stamps exactly what the spawner makes), repeat
the same three bench numbers (0.58 / 1.68 / 17.7 ms), and cite overlapping lines of `editor/canvas.rs`
with different, mostly stale ranges. `git log -S` shows row 100 was added in `9510728` and row 96 in
`132db11`; the later row was added without removing the earlier one.

Recommendation: merge into one row and delete the other. If the 124-row total must be preserved,
split them by responsibility instead:
- 96 → "Editor canvas geometry cache": `canvas.rs:12-56` (thread-local cache keyed on slice pointer,
  length and viewport bits), bench `canvas.rs:323-410`, bundle "none (port implementation)".
- 100 → "Editor preview count equals spawn": `canvas.rs:134-153,295-321`,
  `editor/terrain_preview_tests.rs:8-27`, `count.rs:100-117`, bundle stamp rule `c3:8800-8858`.

If merged instead, section 1 counts become 123 rows (92 match after row 97's flip, or 93 if 97 is left
as-is and only other fixes land).

---

## 4. Rows verified with no defect

- **81** `sim/kill_log.rs:16-24` documents `CAPACITY 50_000`; bundle `c3:14307` is
  `this.list.length >= 5e4 && this.list.shift()`. Ring allocation is deferred to the first record
  (`kill_log.rs:137-139`) and head/len wrap gives FIFO (`:154-166`).
- **82** `visuals/store.rs:19-169`: `GEO: OnceLock<Geo>` at `:25`, all slices `Box::leak`ed at `:54-58,
  79,97,115,127`, parse once at `:160-165`. The 16.7 ms claim is an assertion in
  `visuals/tests/layers_budget.rs:145-175`, but that test is `#[ignore]`d (`:146`); the always-run
  `:121-143` test pins op/layer/point counts, not time. Worth stating as a bench, not a gate.
- **83** `visuals/hill.rs:92` frame `6*radius.max(0.5)`; height `0.1+0.72*s` at `:95`; spread 0.62 at
  `:46`; wander at `:172`; `GRAIN_BUDGET` at `:35,134`. Bundle `m527:473-478` gives
  `a = π/2 + wander + (i-(r-1)/2)*0.62`, `l = 0.1 + 0.72*aimX/F`, entrance `(cos a*0.66, 0.08+0.32
  sin a - 0.2 l)` — all transcribed. `c3:26339` is the size normalisation `aimX/_.j`.
- **84** Skeleton constants verified: `PIN_R 0.28`, `PIN_AT 0.15`, `FACE_R 0.3`, `WHITE_R 0.21`,
  `SOCKET`/`NECRO_EYE` at `visuals/skeleton.rs:19-43`; citations `:51-61,88-101,110-136` all land on
  the claimed code. Bundle `c3:5134` `undead: !0`, `:5144` `risenFrom`, `:18439` `skeleton[f]=1`,
  `:26286` `skeleton[i]`; `SKELETON_*` tokens present in the shader string. Bucket "accepted by the
  rule" (section 3 row 84) accurate.
- **85** `c3:18744` is `gait:{stride:100,sway:0,shift:0,bounce:0}`; ours ignores the phase in
  `visuals/frame.rs:84-90` (`_phase`) and keeps the inverse squash `k`/`1/k` at `:69-76`. Test
  `visuals/tests/slime.rs:69-100` pins the no-pulse and coil behaviour. Bucket accurate.
- **86** `c3:19506-19511` is `min($,max(Q,round(c.length/tt)))` with `Q=6,$=40,tt=24` at `:19557-19559`;
  ours `sim/explosion.rs:73-74` `(cells/24).round().clamp(6,40)` over `WaterField::cells()`. Tests
  `audio/tests/shock_emit.rs:65-133` pin the name and magnitude. Bucket "accepted divergence" accurate.
- **89** `1b` `.tool .unit-icon{height:38px;width:46px}` confirmed; ours `ui/chip.rs:31-52` white tile,
  `ui/chip/unit.rs:14-35` `fit.scale*6.0` at `:30`, tests `ui/chip_tests.rs:71-110` assert ≥2 ink rims,
  eye and pupil fills, white first op.
- **90** `editor/hint.rs:19-37` centred row at `HINT_Y`, test `:67-83` asserts centre within 1 px and y
  within 1 px; `HINT_Y 46`, `HINT_SIZE 12` at `ui/theme.rs:39-40`.
- **91** `ui/topbar.rs:130-135` uses `Titlebar::new(TOPBAR_H)` with the default `controls(true)`;
  comment at `:131-133` records that they were hidden in #22 and restored in #49; tests at `:372-425`
  assert lights present, within the band and clear of the drawn icons. Bucket accurate. **Stale nearby
  note:** section 4 line 187 still says `controls(false)` and "asserts the titlebar has no controls" —
  that describes commit `293b72c`, not the current tree, and directly contradicts row 91.
- **101** `editor/canvas.rs:146-204` and `:157-185` share `terrain_layer::draw` with the field;
  `editor/pointer.rs:99-109,114-120` wall factor 0.75; `spawn.rs:218-249` spacing walk;
  `terrain_layer_props.rs:26-32` frame; `terrain_stamps.rs:58-62,134-137` mine/barrel `radius.min(kind_r)`
  cap; bundle `c3:9427,9539,9616,9700-9712,6970-7031,8800-8815` all resolve to brush/terrain code.
  Bucket accurate.
- **103** `WORDMARK_*`/`wordmark()` absent from `src/ui/topbar.rs` and `src/ui/theme.rs` (only historical
  comments at `topbar.rs:131-132`); missing/accepted-divergence accurate.
- **104** `editor/pointer.rs:88-97` `size*(0.0015*-dy).exp().clamp(4,160)`, ring diameter 2× at
  `:114-120`, composition/clamp tests at `:211-245`; defaults 14 at `theme.rs:146`.
- **105** `editor/pointer.rs:99-109` `brush_size*0.75` for wall, full size otherwise; tests at `:247-277`.
- **106** `sim/spawn_place.rs:23` `TRIES=6`, `:81` `need=1.5*spacing`, `:85-105` jitter-and-clearance
  loop, `:106-108` drop-and-count, `:124-140` capped squared distance. `c3:8914-8928` cited for the
  extracted clearance — valid.
- **110** Bundle quote at `c3:22213` verified byte-for-byte: the `// The head: a long horned skull...`
  comment followed by exactly one `smin(sdEllipse(h-vec2(0.12,-0.04),vec2(0.32,0.24)),
  sdTaper(h,vec2(0.2,-0.02),vec2(0.82,0.05),0.2,0.11),0.1)` and no horn op. Ours at
  `tools/geom/shapes.ts:556` is the same (`:552` is the descriptive note, so the citation lands on the
  note rather than the op — harmless but imprecise).
- **111** Bundle `SNAKE_HEAD_AT = vec2(-1.5,0.0)`, `SNAKE_HEAD_SCALE = 2.3`, `hq = (q-SNAKE_HEAD_AT)/
  SNAKE_HEAD_SCALE` with no pose term, and the agape gate `v_pose.y > 0.02`; our
  `visuals/tests/snake_neck.rs:42-45` pins rest `[−0.5571,0.5592]`, strike `[−0.5085,0.5666]` — lower
  edge rises 0.0486, upper 0.0074 (the row says "unchanged", which the test's 0.01 tolerance allows).
- **113–116** files and symbols all present: `ui/pills_stepper.rs:42-50` calls `editor::wheel_size`
  (`:43`); `battle/chrome.rs:148-174` back button, `:181-210` step button; `battle/hud/teams.rs:13`
  `counts_panel_teams`. Invented/deliberate buckets accurate.
- **118** Bundle `sdSegment` point and the 0.075 half-width verified in `c3:22213`; ours
  `tools/geom/shapes.ts:322-329` holds 0.075 through the wedge and the `(0.06,0.20)` guard rotated
  −0.75. The 0.97×/1.05× figures come from the linked 2026-12-15 reports; no new capture taken.
- **119** Bundle quote `sdEllipse(g - vec2(0.42 + b.x, -0.18 - b.y), vec2(0.33, 0.2))` verified in
  `c3:22213`; the stride-offset claim is accurate. Bucket accurate.
- **120** `tools/geom/shapes.ts:89-94` defines the `arm` op and folds it into the body layer;
  `MAX_LAYERS 15`/`MAX_OPS 23` at `src/visuals/catalogue.rs:19,25`. Bucket accurate.
- **121** `src/app_view.rs:23-43` draws `battle_view::field_only` at `:30`, full-viewport scrim `rt::scrim()`
  at `:33-37`, card at `:39`; `ui/result_theme.rs:109-111` is the `.report{background:rgba(20,18,24,.45)}`
  token; bucket accepted divergence accurate.

Skipped rows 87/88/93/95: no new measurement. While nearby, **section 4 line 184** cites
`battle/terrain_layer_tests.rs:170-183` for the wall-top footprint — that file is 136 lines; the live
assertions are at `terrain_layer_tests.rs:115-135` and `terrain_layer_footprint_tests.rs:108-122`. Row
93's own `battle/ground.rs:27-52` is valid (shadow constants at `:27-34`); row 95's `chart_scale.rs`
constants 160/180/260 are valid.

## 5. Proposed action order (no code changed here)

1. Flip row 97 to `differs` with the replacement text and bucket entry; add the order-pinning test.
2. Decide row 99: either record the border/arrow gaps as `differs`, or restrict the `match` prose to
   what is drawn; add the two failing assertions so the gap is visible.
3. Record row 108's 1 px margin delta, or change `mt/mb` to −2 and pin it.
4. Merge or split rows 96/100; fix `spawn::stroke_area` → `stroke_area_clamped` in both.
5. Sweep the stale citations in §2, and the two stale section 4 notes (lines 184, 187).
6. Update section 1 counts to match whatever rows 97/99 and the 96/100 decision produce.
