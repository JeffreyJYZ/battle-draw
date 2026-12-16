# 2026-12-16 — fix remaining-rows audit findings (97, 99, 108, citations, duplicate 96/100)

## Why

The read-only audit of the remaining PARITY rows (`docs/reports/2026-12-16-remaining-rows-audit.md`) found
one event-ordering mismatch (row 97), two tooltip visual gaps (row 99), a 1 px result-icon margin mismatch
(row 108), stale/overclaimed citations across rows 90, 92, 94, 96–100, 102, 104, 107, 109, 112, 115, 117,
118, duplicate rows 96/100, and stale section 4 notes. Fix the real mismatches and correct the record.

1. **Row 97 editor counts pill order** (`editor/count.rs`, `battle/hud/counts.rs`, tests):
   - Bundle sorts by `(shown count DESC, first-seen index, brush id)`. Ours deliberately keeps first-seen
     order so rows do not swap mid-battle (`battle/hud/counts.rs:5-26`). Decide: either implement the
     bundle's count-descending sort, or keep the stable order as a documented deliberate divergence. If
     keeping, set row 97 to `differs`, add the stable-order test pinning first-appearance order (the audit's
     `rows_keep_first_appearance_order_when_counts_cross`), add a section-3 bucket entry `accepted
     divergence` (stable rows) and update summary counts; if implementing the sort, test it and keep `match`
     with corrected text. Fix the row's citation `editor/chrome.rs:41` (not `:25-28`) and `count.rs:100-117`.
2. **Row 99 chip hover tooltip** (`ui/palette/tooltip.rs`, `ui/theme/palette.rs` or tooltip colour token,
   tests):
   - Border: reference 1 px `#e7e7e7`; ours uses light hairline `#dddddd` / dark `#2f3238`. Match the
     reference colour for the tooltip border (decide/record dark mode: use the same `#e7e7e7` or a stated
     dark counterpart), update the test.
   - Arrow: reference has an 8×8 rotated `:after` arrow under the tooltip (read the exact CSS in
     `1ba73cf.js` for fill/border/position). Ours draws none. Implement the diamond/rotated arrow below the
     tooltip with the same key/token (test element key `tool-tip-arrow`), or if Rune cannot draw it within
     the existing shape API, report why with lines and record the gap. If both fixed, row 99 stays/returns
     `match` with updated citations (`tooltip.rs:9-70,79-154`); if arrow remains, set `differs` with a
     section-3 bucket entry and counts update. Fix stale `palette.rs` citations in row 99 and section 4.
3. **Row 108 result team row icon margins** (`ui/result_teams.rs:101-114`, tests): vertical margins are
   `-3.0`, reference `-2px -4px`. Set vertical margins to `-2.0` (horizontal stays `-4.0`), add/adjust the
   test asserting `margin_top == -2.0`, and update row text/citations.
4. **Duplicate rows 96/100**: split by responsibility, preserving the 124-row numbering (preferred):
   - 96 → editor canvas geometry cache: `canvas.rs:12-56` (thread-local cache keyed on slice pointer,
     length and viewport bits), bench `canvas.rs:323-410` (note it is `#[ignore]`d and prints; do not claim
     it as a gate), bundle "none (port implementation)".
   - 100 → editor preview count equals spawn: `canvas.rs:134-153,295-321` (or exact current lines),
     `editor/terrain_preview_tests.rs:8-27`, `count.rs:100-117`, bundle stamp rule `c3:8800-8858`; fix the
     nonexistent `spawn::stroke_area` symbol to `stroke_area_clamped` (`spawn.rs:33`).
   Both rows keep accurate statuses (match if claims now match; update text/citations).
5. **Stale citations / overclaims** from the audit §2:
   - 92: drop "ground colour is asserted equal to sky" or add
     `assert_eq!(GROUND_COLOR, backdrop::SKY_COLOR)` (passes) and cite `ground.rs:20,55`.
   - 94: cite `terrain_layer.rs:136-142`, `terrain_layer_props.rs:26-32`,
     `terrain_layer_tests.rs:115-135`, `terrain_layer_footprint_tests.rs:108-122` (not `:170-183` past EOF).
   - 98: cite `editor/mod.rs:254-255`, `battle/chrome.rs:18`, `editor_counts_tests.rs:72-84`.
   - 102: cite `ui/palette/drag.rs:9-27`, `palette.rs:51-54`.
   - 109: cite `editor/chrome.rs:71-110` and correct the prose: `start_rect` uses `START_W`/`START_H` and
     `START_PANEL_GAP = 16` against the placed palette, flipping below when the above slot hits the hint
     strip; `START_BOTTOM` is not read.
   - 112: cite `ui/chip/terrain_props.rs:99-101`.
   - 117: cite `tools/geom/shapes.ts:94`, `:176-177`, `:202-203` (layers.ts has no arm token).
   - minor: 90 `theme.rs:39` for hint size, 104 `theme.rs:147-150`, 107 add flex-grow note, 115
     `battle/chrome.rs:181`, 118 `shapes.ts:329` for tip wedge.
   - Section 4 notes: fix stale `controls(false)` line 187 (current code shows traffic lights, matching
     row 91) and the line 184 `terrain_layer_tests.rs:170-183` past-EOF citation.
6. **Bucket/count updates** for any row whose status changes (row 97 and possibly row 99): add section-3
   entries with accurate bucket labels, update the summary counts/buckets and section 1/6 text, and
   script-check the totals (report the numbers; if only row 97 flips to differs, expected 124 rows · match
   92 / differs 25 / missing 1 / invented 6 · buckets accepted divergence 15 / accepted by rule 7 /
   deliberate additions 4 = 26; verify against the actual labels you use).

## Proof

- Fail-on-old/production tests per code change (order/stable test, tooltip border/arrow test, icon margin
  test, sky equality if added); captures only if a tooltip can be shown at 1× without GUI launch, otherwise
  state a still cannot settle it.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-remaining-rows-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`.

## Rules

- Files you own: `src/editor/count.rs`, `src/battle/hud/counts.rs`, `src/ui/palette/tooltip.rs`,
  `src/ui/theme/palette.rs` / `src/ui/theme.rs` only for the tooltip border colour, `src/ui/result_teams.rs`,
  their test modules, `PARITY.md` rows 90–121 and matching section 1/3/4/6/summary lines, the report. Do
  **not** touch `src/sim/**`, `src/audio/**`, `src/battle/terrain*`, `src/visuals/**`, `tools/geom/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-remaining-rows-fixes.md`: each fix with before/after, fail-on-old proofs, any
deferred item with lines, row/section edits, bucket/count updates and scripted counts.
