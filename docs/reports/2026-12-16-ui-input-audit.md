# 2026-12-16 UI/input audit: PARITY rows 66 through 78

Read-only audit. No source edits, no build, no capture, no commit. Tree at `6892961`, branch `main`. Bundle evidence is `docs/research/assets/1ba73cf.js` (one minified line, `1b`) and `docs/research/assets/c3e6031.pretty.js` (`c3`). Line numbers below are from the files as read this turn.

## Verdict summary

| Row | Verdict | Main finding |
|---|---|---|
| 66 | match | Values agree; PARITY citation range is stale. |
| 67 | match with documented screen split | Space is battle-only here; editor hint still advertises it. |
| 68 | match | One fixed tick, no banking; both citations are stale or incomplete. |
| 69 | differs / stale claim | "three stat lines" is false: five are printed and tested. Keypad digits and Backquote gating are unrecorded. |
| 70 | match | Key and values agree; storage backend is a documented divergence. |
| 71 | match | Both absent. |
| 72 | invented, accurately recorded | Zero `undo`/`ctrlKey` in `c3` confirmed. |
| 73 | differs | Space on editor is inert, keypad digits accepted, cited `keys.rs` arms are dead through the real router, wheel bundle cite is wrong. |
| 74 | match | Circle walk and recount agree; PARITY cite points at a digit branch. |
| 75 | differs | Bundle never sets `--brush-color`; our disc and ring use different colour and alpha. |
| 76 | match | Static style agrees; hover/active CSS is not drawn and not claimed. |
| 77 | match | Fonts and palette agree; palette assertion is in a different file than cited. |
| 78 | differs / stale overclaim | Determinism test is narrow; 5000x600 is an ignored benchmark that only prints, and `REPORT.md` makes neither claim. |

## Row 66, Result-in animation

Bundle, `1b:3`: `#result{animation:result-in .35s cubic-bezier(.3,1.6,.6,1)}` and `@keyframes result-in{0%{opacity:0;transform:translateX(-50%) scale(.6)}}`.

Ours, `src/ui/result.rs:160-171`: `result_in_with(0.35)` returns `Curve::tween(0.35, Easing::cubic(0.3, 1.6, 0.6, 1.0))` and `Transition::scale(0.6).combined(Transition::opacity()).allow_small_scale()`. Wired at `src/ui/result.rs:79,88-89` via `.transition(enter).transition_motion(curve, curve)`. Test `src/ui/result_anim_tests.rs:9-22` asserts the curve, duration propagation, insert scale `0.6` and opacity `0`.

Verdict: **match**. `allow_small_scale` is necessary because Rune clamps a transition's scale to `[0.9, 1.1]` (`result.rs:158-159`). The test pins the values, not the view wiring; the wiring is present on the code path.

Stale citation: `PARITY.md:89` points at `src/ui/result.rs:139-156`, which is the action button tail and a doc comment. The implementation is at `:160-172`, the wiring at `:79,88-89`.

Proposed row text:

`| 66 | Result-in animation | match | src/ui/result.rs:79,88-89,160-172, src/ui/result_anim_tests.rs:9-22 | 1b #result animation result-in .35s cubic-bezier(.3,1.6,.6,1), keyframes 0% opacity 0 and scale(.6) | duration, curve and start scale/opacity agree; allow_small_scale defeats Rune's [0.9,1.1] clamp; test pins values, view wiring read separately |`

Regression assertion: dump the result screen and assert its transition curve equals `Curve::tween(0.35, Easing::cubic(0.3, 1.6, 0.6, 1.0))` and its insert rules have scale `0.6`, opacity `0`. Green today; it fails if `.transition` or `.transition_motion` is dropped.

## Row 67, Speed controls

Bundle `1b:3` `onKey` binds only Space for pause (`"Space"===t.code` calls `setPaused(!e.paused)`). A case-insensitive search for `speed` in `1ba73cf.js` returns no hit. Ours, `src/run_keys.rs:80-86`, toggles `s.paused` on `" "` only when `s.screen == Screen::Battle`. No speed or rate field exists in `src/ui` or `src/battle/chrome.rs`.

Verdict: **match** for "both pause-only". The row cites `none` on both sides, which is not evidence; add the absence evidence above.

Recorded divergence to carry into the row: the editor hint advertises Space (`src/editor/hint.rs:12`) but the editor does not bind it. See row 73.

Proposed row text:

`| 67 | Speed controls | match | src/run_keys.rs:80-86 | 1b onKey Space only, no speed string in 1ba73cf.js | both expose pause and no speed multiplier; ours takes Space only on the live battle, so the editor hint advertises a key the editor does not take (row 73) |`

## Row 68, Period steps one tick

Bundle: `1b:3` `"Period"===t.code&&e.paused` calls `e.stepOnce()`; `c3:10398-10399` `this.loop.paused && this.loop.stepOnce()`; `c3:8749-8751` `stepOnce(){this.tick()}`; the loop's tick callback at `c3:10218-10227` calls `this.sim.step()`; `sim.step()` advances by the fixed `B.a` (`c3:6829-6830`, `B.a = 1/60` at `c3:10858` and `c3:8727`). No accumulator is touched by `stepOnce`.

Ours: `src/run_keys.rs:124-128` calls `step_once(s)` on `"."` while `s.paused`; `src/run_keys.rs:192-209` calls `b.tick(1.0 / 60.0)`, increments `s.ticks`, pumps audio for `1/60`, and calls `finish_if_done()`. No banking path exists in the branch.

Verdict: **match** on one fixed tick and no banking. The row's own note "no banking" is correct.

Stale citations: `PARITY.md:91` cites `src/run_keys.rs:59-65`, which is `on_key` plus the report-gate doc comment, not Period. The live code is `:124-128` and `:192-209`. The bundle cite (`1b` Period string only) should also name `c3:10398-10399`, `:8749-8751`, `:10226`, `:10858`.

Proposed row text:

`| 68 | Period steps one tick | match | src/run_keys.rs:124-128,192-209 | 1b Period gate, c3:10398-10399,8749-8751,10226,10858 | one fixed 1/60 tick, nothing banked; ours also increments the tick counter, pumps audio for that tick and checks finish |`

Regression assertion: in a paused battle, assert world time advances exactly `1.0/60.0` per `"."` and that a second press after resume advances no extra tick. Green today; it fails if the branch starts calling a catch-up loop.

## Row 69, Digit slots and Backquote

Bundle `1b:3` `onKey`: `/^Digit[1-9]$/.test(t.code)` selects `Number(t.code.slice(5))-1`; `"Backquote"===t.code` calls `toggleStats()`. `c3:10481-10497` shows `stats()` returns five lines: fps/tick, units, bullets/draw, shots/hits/charges landed, infected/turned/set alight.

Ours: `src/run_keys.rs:140-145` handles digits on the actual router; `src/editor/keys.rs:25-31,59-61` is a second, duplicate digit branch. Both match on `Key::Text` text, so keypad digits also select slots; `src/editor/keys.rs:25-27` documents this difference from the reference's physical `Digit*` code. Backquote is handled at `src/run_keys.rs:103-109` and only when `s.screen == Screen::Battle`. Stats block `src/ui/stats.rs:126-155` returns **five** lines; `src/ui/stats_tests.rs:24-37` asserts `lines.len() == 5`.

Mismatches:

1. **Stale claim, "three stat lines".** `PARITY.md:92` and `src/ui/stats.rs:10-12` both say three; code and test say five. Both last lines are drawn by `block()` at `src/ui/stats.rs:165-173`. Reachability: every Backquote toggle on the battle screen. Behavioural size: medium for the debug overlay, two extra lines of readable counters; no sim effect.
2. **Unrecorded extra binding.** Keypad digits select slots on the editor. Reachability: numpad 1 through 9 while the editor is in front. Behavioural size: small, one extra slot-selection path.
3. **Unrecorded screen gate.** Backquote toggles stats only on Battle; the bundle's one-screen app toggles it wherever the player is. Reachability: Backquote on Editor or Result does nothing here. Behavioural size: small, no state loss.
4. **Stale citation.** `PARITY.md:92` cites `src/editor/keys.rs:25-31` and `src/ui/stats.rs` but not the live digit route at `src/run_keys.rs:140-145`, the Backquote route at `:103-109`, or the five-line assertion at `src/ui/stats_tests.rs:24-37`.

Failing assertions to write:

- `assert_eq!(crate::ui::stats::lines(&battle, &stats).len(), 3)` fails today with 5. Prefer pinning the truth: assert five lines and assert `lines[3].starts_with("shots ")` and `lines[4].starts_with("infected ")`.
- A numpad digit event asserted not to change `editor.selected_brush_slot` fails today.
- A Backquote event on `Screen::Editor` asserted to toggle `editor.debug_stats.open()` fails today.

Proposed row text:

`| 69 | Digit slots and Backquote | differs | src/run_keys.rs:103-109,140-145, src/editor/keys.rs:25-31,59-61, src/ui/stats.rs:126-155, src/ui/stats_tests.rs:24-37 | 1b Digit[1-9] selectSlot and Backquote toggleStats, c3:10481-10497 five stats lines | digits pick nth chip; ours also takes keypad digits (bundle reads physical Digit codes), Backquote is battle-only here, and the block prints five lines, not three; the old "three stat lines" claim is stale |`

## Row 70, Mute persisted

Bundle: `c3:7780` `C = "battle-draw:muted"`, `:7880` `this.muted = "1" === localStorage.getItem(C)` inside `try {} catch {}`, `:7982-7986` `setItem(C, this.muted ? "1" : "0")` in `try {} catch {}`. Missing, `"0"` or any other value reads unmuted.

Ours: `src/prefs.rs:36` `KEY = "battle-draw:muted"`, `:91-102` `muted()` compares to `Some("1")` and `store()` writes `"1"` or `"0"`, `src/app.rs:141` reads before engine construction and `:160-166` writes once on toggle. `src/prefs_store_tests.rs:94-120` proves round-trip and exact file fields, `:138-163` proves broken files load unmuted.

Verdict: **match** on key, values and read semantics. Storage medium differs: Rune `Prefs` JSON in the platform config directory instead of `localStorage`, but that is documented at `src/prefs.rs:12-23`, so it is a documented divergence, not a mismatch.

Proposed row text:

`| 70 | Mute persisted | match | src/prefs.rs:34-36,91-102,117-165, src/app.rs:141,160-166, src/prefs_store_tests.rs:94-120 | c3:7780 key, :7880 read, :7982-7986 write | same key and "1"/"0" values, missing or foreign value unmuted; store is Rune Prefs JSON in the platform config dir rather than localStorage, documented in prefs.rs:12-23 |`

## Row 71, Save/load drawing

Bundle: the only `localStorage` uses are the mute read and write at `c3:7880` and `:7985`; `load` at `:7927` is audio preset loading, and `loadReport` at `:10146-10347` is a rendering helper. No drawing persistence.

Ours: no drawing save or load in `src/editor`, `src/app.rs` or `src/run.rs`; `src/editor/hint.rs:5` explicitly says no save hint.

Verdict: **match**, both absent. Add the named absence evidence; the current `none | bundle: mute only` is not independently checkable.

Proposed row text:

`| 71 | Save/load drawing | match | src/editor/hint.rs:5, no drawing persistence in src/ | c3:7880,7985 only localStorage uses are mute; :7927 is audio presets | both absent, no save/load of the drawing and no session reload |`

## Row 72, Undo/redo strokes

Bundle: a case-sensitive search of `c3` for `undo`, `ctrlKey` and `metaKey` returns no hit; `1b` hint at `1ba73cf.js:3` has no undo key.

Ours: `src/editor/history.rs` holds the stacks; `src/editor/keys.rs:44-53` binds U, R, Cmd-Z, Shift-Cmd-Z and Cmd-Y; `src/run_keys.rs:149-166` reaches that handler on the editor screen only, and `src/run_keys.rs:153` lets only `Key::Command(_)` through a modifier chord. `src/editor/undo_redo_tests.rs` drives the production handler.

Verdict: **invented**, and the recorded claim is accurate. One precision to add: there is no Ctrl chord, only Command; U and R are bare keys. The reference has no counterpart at all.

Proposed row text:

`| 72 | Undo/redo strokes | invented | src/editor/history.rs, src/editor/keys.rs:44-53, src/run_keys.rs:149-166, src/editor/undo_redo_tests.rs | zero undo, ctrlKey or metaKey in c3; 1b hint has no undo | kept by user: U/R plus Cmd-Z, Shift-Cmd-Z and Cmd-Y on the editor only, no Ctrl chord, no reference counterpart |`

## Row 73, Draw/erase/wheel/C/Tab

Bundle: hint and `onKey` at `1b:3`; draw and erase sweep at `c3:9663-9681`; wheel law at `c3:9471-9477`; cursor ring at `c3:9704-9712`; `eraseCircle` at `c3:6959-6969`.

Ours: draw/erase/wheel at `src/editor/pointer.rs:18-56,84-97`; router at `src/run_keys.rs:80-145`; hint at `src/editor/hint.rs:12`.

Mismatches and citation defects:

1. **Unrecorded Space gate.** `src/editor/hint.rs:12` advertises "Space to pause" on the editor, but `src/run_keys.rs:80-86` returns false when `s.screen != Screen::Battle`. `src/run_keys.rs:78-79` documents the reason. Branch: editor + Space, every drawing session. Behavioural size: small, an inert advertised key, no data loss.
2. **Unrecorded keypad binding.** `src/run_keys.rs:48-51` and `src/editor/keys.rs:25-31` match text, so numpad digits select slots. Branch: editor + numpad digit. Behavioural size: small, extra binding.
3. **Dead cited bindings.** `src/editor/keys.rs:19-42` handles Tab, digits, E and C, but `src/run_keys.rs:113-145` handles the same keys first on the editor and returns, so those four arms are unreachable through `run_keys::on_key`. Only undo/redo reaches `editor::on_key` via `src/run_keys.rs:159-163`. `PARITY.md:96` cites `keys.rs:19-56` as the bindings that agree, which overclaims: they are duplicates, not the live path. Behavioural size: no runtime effect today, but a reorder of `chain` would silently change behaviour.
4. **Stale bundle citation.** `PARITY.md:96` cites `c3:6959-6969` for draw/erase/wheel. That range is `eraseCircle`. The wheel law is `c3:9471-9477` and the ring `:9704-9712`; the drag paint/erase is `:9663-9681`. Rows 104 and 105 already carry the correct ranges.

Verified agreement: primary drag draws a stroke, secondary drag or erase mode sweeps, and `wheel_size` implements `size * exp(0.0015 * -dy)` clamped to 4..160 (`src/editor/pointer.rs:95-97`, `c3:9471-9477`).

Failing assertion: assert that a Space event on `Screen::Editor` is consumed. It returns false today. A second useful assertion is that `editor::keys::on_key` no longer claims Tab, digits, E or C; those four arms return true today.

Proposed row text:

`| 73 | Draw/erase/wheel/C/Tab | differs | src/editor/pointer.rs:18-56,84-97, src/run_keys.rs:80-145, src/editor/hint.rs:12 | 1b hint and onKey, c3:9663-9681 draw/erase, c3:9471-9477 wheel, c3:9704-9712 ring | draw, secondary erase, wheel law and C/Tab agree where live; unrecorded: editor hint advertises Space but the editor does not take it, keypad digits select slots, and the Tab/digit/C/E arms in editor/keys.rs are dead behind run_keys::chain; c3:6959-6969 is eraseCircle, not wheel |`

## Row 74, Erase as field sweep

Bundle: `c3:6959-6969` `eraseCircle` queries a radius and frees every unit whose centre is inside, then `groups.leave`; `c3:9663-9681` walks the drag in `max(1, ceil(len / max(2, 0.5 * radius)))` steps, last centre at the pointer.

Ours: `src/editor/sweep.rs:18-31` reproduces the step count and last centre; `:37-50` tests the unit centre against the radius; `:56-79` cuts the ink; `src/run_keys.rs:213-230` frees held units and calls `sync_cohorts()` at `:228`; `src/sim/world.rs:146-157` recounts live cohort members. `src/ui/battle_debug.rs:22-29` attaches the drag handler only while `!battle.started`, so the `started` guard at `src/run_keys.rs:220-222` is not reachable from that path.

Verdict: **match** on circle walk, centre test and cohort recount.

Stale citation: `PARITY.md:97` cites `src/run_keys.rs:144`, which today is the editor digit branch (`if editor && is_slot_digit(digit)`). The erase code is `:211-246`. The row also attributes "cohort recount" to `src/editor/sweep.rs:37-90`; that lives in `src/run_keys.rs:228` and `src/sim/world.rs:146-157`.

Proposed row text:

`| 74 | Erase as field sweep | match | src/run_keys.rs:211-246, src/editor/sweep.rs:18-79, src/sim/world.rs:146-157, src/ui/battle_debug.rs:22-29 | c3:6959-6969 centre-in-radius erase with groups.leave, c3:9663-9681 step max(2,r/2) walk | circle walk and recount agree; ours also cuts the drawing because ink and field are separate, and the handler is attached only while the round is held |`

## Row 75, Brush cursor ring

Bundle, `1b:3`: `#brush{background:rgba(0,0,0,.07);border:1.5px solid #000;border:1.5px solid var(--brush-color,#000);border-radius:50%;opacity:0;transition:opacity .12s}`; in the `@supports color-mix` block, `background:color-mix(in srgb,var(--brush-color,#000) 7%,transparent)`; `#brush.visible{opacity:.8}`; `#brush.erasing{background:rgba(208,74,58,.06);border-color:#d04a3a;border-style:dashed}`.

Ours: `src/editor/cursor.rs:71-108` draws a 40-segment disc plus a stroke, with 12 dashes at 55% duty in erase mode. `src/editor/mod.rs:225` passes `s.brush_rgb()`; `src/editor/mod.rs:121-127` returns the selected brush's colour. `src/editor/cursor.rs:78-88` fills with that brush colour at alpha `0.07`, or erase red at `0.06`. `src/editor/cursor.rs:46-53` strokes the normal ring with `(0.12,0.12,0.14)` at alpha `0.7` and the erase ring with `#d04a3a` at alpha `0.9`. `src/editor/cursor_tests.rs:119-145` asserts the brush tinted disc.

Mismatch: **`--brush-color` is never assigned in the bundle.** It appears exactly twice in `1ba73cf.js`, both in the CSS declarations quoted above, and nowhere in an inline style or script. The reference therefore paints a **black disc at 7%** and a **black 1.5 px ring at element opacity 0.8** in the normal state, and a red `#d04a3a` ring at the same 0.8 in erase state. Ours paints a **brush-tinted disc at 7%**, a **neutral `(0.12,0.12,0.14)` ring at 0.7**, and an **erase ring at 0.9**. We also draw no 0.12 s opacity transition, so the ring appears instantly on entry.

Branch: every pointer-over-canvas frame on the editor, and the held battle field at `src/editor/mod.rs:117-119`. Behavioural size: small visual. Geometry, diameter and dash pattern agree; the delta is colour and a few 8-bit alpha levels on a 1.5 px ring and a faint disc over a white canvas, visible only in a close 1x crop. The existing test `the_fill_carries_the_brush_colour` pins our side of the mismatch, so it is evidence, not a guard against the bundle.

Failing assertion: change `src/editor/cursor_tests.rs:119-145` to assert the fill is black at 7%, or assert `ring_color(false).alpha() == 0.8`. Both fail today (brush tint, `0.7`).

Proposed row text:

`| 75 | Brush cursor ring | differs | src/editor/cursor.rs:45-108, src/ui/theme.rs:57-61, src/editor/cursor_tests.rs:100-160 | 1b #brush border var(--brush-color,#000), background black 7%, visible opacity .8, erasing red .06 and dashed border | diameter, dashed erase ring and 6% erase fill agree; bundle never assigns --brush-color, so its normal disc is black 7% and ring black at .8, while ours tints the disc with the selected brush at 7% and strokes neutral at .7, erase at .9; no .12s opacity transition; small visual delta, cursor_tests.rs pins the tinted disc |`

## Row 76, Start pill style

Bundle, `1b:3`: `.big-button{background:#f74444;border:2.5px solid #1d1a22;border-radius:999px;box-shadow:0 3.5px 0 #1d1a22;font:24px/1.15 "Luckiest Guy";letter-spacing:.03em;padding:9.5px 29px 1.5px;text-shadow:0 1.7px 0 #1d1a22;text-transform:uppercase}` and `#start{bottom:120px;left:50%;position:fixed;z-index:25}`.

Ours: `src/battle/chrome.rs:21-36` declares `START_W 133`, `START_H 44`, `START_BOTTOM 120`, fill `#f74444`, ink `#1d1a22`, border `2.5`, lift `3.5`, text size `24`, text shadow `1.7`; `:47-70` applies them, with radius `START_H * 0.5 = 22`, equivalent to `999px` on a 44 px pill, and tracking `0.7` against the bundle's `0.03em * 24 = 0.72`.

Verdict: **match** for the static fill, ink and type named in the row. `.big-button:hover{transform:... scale(1.04)}` and `:active{box-shadow:0 1px 0 ...}` are not drawn; the row does not claim them, so keep them out or record them explicitly.

Citation precision: `PARITY.md:99` cites `src/battle/chrome.rs:52-75`; the constants live at `:21-36` and the label at `:63-69`.

Proposed row text:

`| 76 | Start pill style | match | src/battle/chrome.rs:21-36,47-70 | 1b .big-button and #start | fill #f74444, ink #1d1a22, 2.5px border, 3.5px lift, 24px Luckiest Guy, 1.7px text shadow, 120px bottom and centring agree; radius 22 equals 999px on a 44px pill; hover/active CSS not drawn and not claimed |`

## Row 77, Fonts and theme

Bundle, `1b:3`: body `font-family:system-ui,-apple-system,Segoe UI,Roboto,Ubuntu,Cantarell,Noto Sans,sans-serif,"Segoe UI"`; `.big-button`, `#result-text` and `.report-title` lead `"Luckiest Guy"` with the same system fallbacks.

Ours: `src/ui/theme.rs:63-90` declares `DISPLAY` as `System Font, Segoe UI, Roboto, ...`, `TITLE_FACE` leading `Luckiest Guy`, and `TITLE_FONT` plus three Roboto cuts bundled as `FONTS`. `src/main.rs:65` registers `ui::theme::FONTS`. The four files exist under `assets/fonts/` with their licence text. Palette bytes are asserted at `src/ui/theme/palette.rs:126-136` (`ink` byte `0x06`, `tab_active` byte `0x2f`), and face assertions at `src/ui/theme.rs:223-243`.

Verdict: **match**. Both lead the display face with Luckiest Guy and keep the body on a system grotesque; Roboto is a fallback in both lists, not a lead. `System Font` in Rune resolves to the same platform face as the bundle's `system-ui`, so no user-visible fallback difference.

Citation gap: `PARITY.md:100` cites `src/ui/theme.rs:63-88` and says "palette asserted", but the exact-byte palette assertions are in `src/ui/theme/palette.rs:126-136`, a different file. Add that citation.

Proposed row text:

`| 77 | Fonts and theme | match | src/ui/theme.rs:63-90,223-243, src/ui/theme/palette.rs:126-136, src/main.rs:65 | 1b body system-ui/Roboto fallback list, Luckiest Guy on .big-button, #result-text and .report-title | four faces bundled and registered, title leads Luckiest Guy, body stays on the platform grotesque with Roboto as fallback, ink and tab_active bytes asserted |`

## Row 78, Determinism and 5000x600

Bundle-side claim cited by the row is `REPORT.md`. The only `REPORT.md` is `docs/research/REPORT.md`; a case-insensitive search for `determin`, `5000`, `600`, `same seed` and `seed` finds no determinism or 5000x600 claim. The single hit is the word `determines` at `docs/research/REPORT.md:33`, which says drawn ink area determines unit count and HP. There is no root-level `REPORT.md`.

Ours: `src/sim/battle_tests_sim.rs:86-100` `determinism_1000` builds two seed-99 normal battles, runs 1000 fixed ticks each and compares sample count, `result_metric()` and `done`. It does not compare per-unit position, hp, alive flags or the full world state. `src/sim/battle_tests_sim.rs:113-140` `bench_5000` is `#[ignore]`, fields 5000 units and calls `tick_force` 600 times, then only `println!("BENCH 5000x600: {:?}", t.elapsed())`. There is no assertion, no threshold, and the default suite never runs it.

Verdict: **differs / stale overclaim**. The row says `match` and "code read, not run", but the reading does not support either half of the claim. Determinism is checked narrowly, and 5000x600 is a benchmark that prints, not a test that proves anything. Stale citation: `REPORT.md` names no such claim.

Branch and reachability: the determinism test runs in the default suite; the benchmark is reachable only with an explicit ignored-test run. Behavioural size: no runtime behaviour, but large claim size, since the row presents two verified properties where one narrow comparison and one print statement exist.

Failing assertion: assert that `bench_5000` executes in a normal `cargo test` run, or assert it checks an elapsed-time bound; both fail today because of `#[ignore]` and the absence of an assertion. To strengthen the determinism half, add a per-unit comparison after the 1000 ticks (`alive`, `pos`, `hp`), which the current three assertions do not cover.

Proposed row text:

`| 78 | Determinism and 5000x600 | differs | src/sim/battle_tests_sim.rs:86-100,113-140 | docs/research/REPORT.md makes no determinism or 5000x600 claim; only "determines" at line 33 | determinism_1000 runs two seed-99 battles for 1000 ticks and compares sample count, result metric and done, not full world state; bench_5000 is #[ignore] and only prints elapsed time, with no assertion; the old match claim is stale |`
