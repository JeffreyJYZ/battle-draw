# 2026-12-16 UI/input fixes: PARITY rows 66 through 78

Implementation of `docs/briefs/2026-12-16-ui-input-fixes.md` against the findings in
`docs/reports/2026-12-16-ui-input-audit.md`. Tree at `9919565`, branch `fix/core-stats-bundle`,
shared with other lanes; only the brief's owned files were edited. No commit, no push, no GUI
launch, no capture script.

## Fixes, before and after

### Row 69, five lines and Backquote

- `src/ui/stats.rs:10-13`: the doc comment said the port prints three lines because the last two
  counters were unavailable. It now says it prints all five, with the bundle citation
  (`c3:10481-10497`) and the 2026-12-16 attribution. The five lines were already produced by
  `lines()` at `src/ui/stats.rs:127-156` and asserted at `src/ui/stats_tests.rs:24-39`; the test now
  also pins `lines[3].starts_with("shots ")` and `lines[4].starts_with("infected ")`.
- `src/run_keys.rs:109-116`: Backquote was gated on `s.screen == Screen::Battle`. The gate is gone,
  so it toggles the always-present `s.editor.debug_stats` on Editor and Battle; the Result screen
  still takes only Escape because its report gate returns earlier (`:77-84`). Test
  `backquote_toggles_stats_on_the_editor_and_battle` covers all four screens.
- Physical digits: Rune's `KeyEvent` carries only `key: Key` and `mods: Mods`
  (`rune-edit/src/keys.rs:413-417`); the physical `Digit1`/`Numpad1` code exists only on
  `PhysicalInput` (`rune/src/input/physical_input.rs:32-54`) and never reaches `on_key`. The
  text-based `is_slot_digit` at `src/run_keys.rs:54-58` stays, and the keypad extra binding is
  recorded as a divergence in row 69's delta and section 3 rather than invented away.
- Row 69's stale citations replaced: the live digit route (`:147-152`), Backquote route
  (`:109-116`), five-line test and corrected stats comment now appear in both the PARITY row and
  the audit report reference.

### Row 73, hint keys and dead arms

- `src/run_keys.rs:85-92`: Space used to toggle pause only on Battle while the editor hint
  (`src/editor/hint.rs:12`) advertised it. Space now toggles pause on Editor and Battle; the
  Editor already draws the paused pill (`src/editor/mod.rs:258-260`), so the advertised key has a
  visible effect. `period_is_inert_where_it_cannot_step` was updated: the editor can pause but has
  no sim, so Period remains inert. The hint text itself was not changed, so row 90's exact-key test
  still holds.
- `src/editor/keys.rs`: removed the Tab, 1-9, E and C arms and the local `is_slot_digit`; the file
  now owns only T, U, R and the Command chords (`:12-28`). Those four keys still work through
  `run_keys::chain` (`:120-152`), so no player binding was lost. The dead-arm assertion lives in
  `src/editor/keys_live_tests.rs`; `src/editor/undo_redo_tests.rs` now drives digit and C through
  the live router, which is where the history test's brush pick and clear actually happen.
- `src/editor/cursor.rs` and `src/editor/cursor_tests.rs`: the stale `c3:6959-6969` wheel citation
  is gone from row 73. That range is `eraseCircle`; row 73 now cites drag/erase `c3:9663-9681`,
  wheel `c3:9471-9477` and ring `c3:9704-9712`, while row 74 keeps `c3:6959-6969` for the erase.

### Row 75, cursor ring colours

- `src/editor/cursor.rs:48-58,77-115`: the disc is black at 7% (`Color::BLACK.alpha(0.07)`) and the
  normal ring black at 0.8; the erase ring is `#d04a3a` at 0.8. Before, the disc was tinted with
  the selected brush through `srgb_decode` and the rings were neutral `(0.12,0.12,0.14)` at 0.7
  and erase red at 0.9. The bundle never assigns `--brush-color` (`1ba73cf.js`, two CSS uses), so
  the fallback `#000` always wins. `cursor_shape` keeps its `brush` argument as `_brush` for the
  existing callers; `brush_rgb()` remains available but no longer tints the disc.
- `src/editor/cursor_tests.rs` and the new `src/editor/cursor_color_tests.rs`: the test that pinned
  the tinted disc is now `the_fill_stays_black_for_every_brush`, with the 2026-12-16 attribution in
  its doc comment, plus `the_normal_ring_is_black_at_0_8` and the erase ring at 0.8.

### Row 78, determinism and 5000x600

- `src/sim/battle_tests_sim.rs:86-114`: `determinism_1000` still compares sample count, result
  metric and `done`, and now also compares `world.tick`, `world.time`, `world.samples`, every
  projectile's Debug snapshot and `unit_snapshot()`, which formats every `Unit` (including its
  nested stance, corpse, necro, slime, giant and dragon state) for both seed-99 worlds after 1000
  ticks. `Unit` derives Debug, so a new field cannot silently escape the comparison.
- `:132-162`: `bench_5000` stays `#[ignore]`; its doc comment now says plainly that it fields 5000
  units, ticks 600 times, only prints elapsed wall clock and asserts nothing. The stale
  `REPORT.md` citation is removed from the row; `docs/research/REPORT.md` makes no determinism or
  5000x600 claim, only "determines" at line 33. The measured 3.27 s in `SIM.md:299` belongs to that
  ignored benchmark and is not a threshold.

### Citations fixed in the other rows

Rows 66, 67, 68, 70, 71, 72, 74, 76 and 77 now carry the audit's proposed citations and wording:
result animation `:79,88-89,160-172` and its test; Space at `run_keys.rs:85-92`; Period at
`:131-135,199-216`; mute key/read/write; the named absence evidence for save/load; undo/redo with
the reminder that there is no Ctrl chord; erase at `run_keys.rs:218-237` and cohort recount at
`world.rs:146-157`; the start-pill constants at `chrome.rs:21-36,47-70`; and the palette byte
assertions at `theme/palette.rs:126-136`. Citations were re-read after `cargo fmt` and adjusted
where formatting moved a line.

## Fail-on-old proofs

The new tests were added first and run against unmodified production code, then the fixes were
applied and the same tests re-run. Targeted `--lib` and `--bin battle-draw` runs:

| Test | Before (rc, message) | After |
|---|---|---|
| `editor_on_key_no_longer_claims_tab_digit_e_or_c` | 101, `"\t" must fall through the direct handler (2026-12-16)` | ok |
| `the_fill_stays_black_for_every_brush` | 101, `left: (0.013411746, 0.013411746, 0.0173891)`, `right: (0.0, 0.0, 0.0)` (blue brush tinted the disc) | ok |
| `the_normal_ring_is_black_at_0_8` | 101, `left: "#616169b3"`, `right: "#000000cc"` | ok |
| `space_pauses_the_editor_and_a_live_round` | 101, `editor: the advertised Space must pause the editor`, `left: false`, `right: false` | ok |
| `backquote_toggles_stats_on_the_editor_and_battle` | 101, `editor: no stats block` | ok |
| `the_block_prints_the_reference_lines_it_can_measure` | ok before and after: the stale claim was a comment, not behaviour | ok |
| `determinism_1000` | ok before and after: this is a strengthening, not a behaviour fix | ok |

The first gate attempt returned 101 because `src/editor/undo_redo_tests.rs:204-209` still drove
digit and C through `editor::on_key`. That test now uses `press_live`, and the final gate is green.

Follow-up, same turn set: `src/run_keys_tests_chain_toolbar.rs` reached 202 lines once `cargo fmt`
re-wrapped the compressed assertion. Nothing was trimmed to fit. The `Backquote` test was moved
intact, with its original five-line doc comment, full assertions and 2026-12-16 attribution, to the
new adjacent module `src/run_keys_tests_stats.rs`, registered from the owning hub
`src/run_keys_tests.rs`. No assertion or attribution changed.

## Deferred with lines

- Physical `Digit[1-9]` filtering: `KeyEvent` has no code discriminator
  (`rune-edit/src/keys.rs:413-417`); `PhysicalInput` does (`rune/src/input/physical_input.rs:32-54`)
  but is delivered to `on_physical_input` handlers, not to `run_keys::on_key`. Keypad slots stay a
  documented divergence in row 69 and section 3.
- 0.12 s opacity fade: the bundle sets `#brush{transition:opacity .12s}` and
  `#brush.visible{opacity:.8}`. Here `BrushCursor` holds only x/y/visible
  (`src/editor/cursor.rs:25-30`) and `editor::view` rebuilds the canvas shape from that state each
  frame (`src/editor/mod.rs:223-262`); there is no fade alpha or frame-time state, and the frame
  loop that could advance it lives outside this lane's files. Recorded, not faked.
- Editor stats overlay: toggling on Editor now changes the state but no overlay appears there.
  `src/ui/battle_debug.rs:45-46` calls `stats::block(&s.editor.debug_stats, battle, viewport)`,
  which needs a `&Battle` (`src/ui/stats.rs:159`); `back_to_editor` clears the battle
  (`src/app.rs:172-179`), and the Editor's first entry has none. Printing zeroed counters would
  invent state, so this is reported rather than drawn.
- 1x capture: `demo.rs:392,1216-1218` defines a `cursor` snap state and Rune's `--snap` is headless,
  but `tools/capture.sh` is opt-in by the user in this repo, and a before/after pair would require
  reverting production code in a shared tree. No still was taken; the colour assertions above are
  the evidence.
- `src/run_tests_keys.rs:94` still says "three lines this port can measure" in a test comment for
  `run.rs`; that file is outside this lane's ownership. The same claim is corrected in the owned
  `stats.rs` and in PARITY row 69.

## PARITY edits and counts

Both parity tables were checked row by row for 66-78. Status changes: 69, 73, 75 and 78 moved
`match` to `differs`. Section 3 gained those four rows with buckets: 69 and 73 accepted divergence
(the same keypad binding), 75 and 78 accepted by the rule (no per-frame opacity state; a
print-only ignored benchmark with no bundle-side claim).

Scripted count check over `PARITY.md` (`awk`, section 2 status column and section 3 bucket column):

```
SECTION2 124
STATUS match 89
STATUS differs 28
STATUS missing 1
STATUS invented 6
SECTION3 29
BUCKET accepted by the rule 9
BUCKET accepted divergence 16
BUCKET deliberate additions 4
```

These agree with the summary table (89/28/1/6 = 124) and the line stating 29 differs-or-missing
rows bucketed 16/9/4/0.

## Gate

`cargo fmt`, `cargo fmt --check`, then `scripts/gate.sh` unpiped to
`/tmp/bd-ui-input-fixes-gate.log`.

```
GATE_EXIT=0
1703:test result: ok. 1483 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 82.02s
1757:test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.29s
1763:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The 17 ignored tests include `bench_5000`. After the follow-up split, affected file counts are
`run_keys_tests_chain_toolbar.rs` 174, `run_keys_tests_stats.rs` 35, `run_keys_tests.rs` 184,
`keys_tests.rs` 172, `keys_live_tests.rs` 56, `cursor_tests.rs` 166 and `cursor_color_tests.rs` 53,
all under the 200-line cap.
