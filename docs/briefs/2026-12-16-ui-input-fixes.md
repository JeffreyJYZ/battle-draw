# 2026-12-16 — fix the rows 66–78 UI/input mismatches and stale claims

## Why

The read-only audit of PARITY rows 66–78 (`docs/reports/2026-12-16-ui-input-audit.md`) confirmed rows 66,
67, 68, 70, 71, 72, 74, 76 and 77, flagged stale/overclaimed rows 69 and 78, and found unrecorded mismatches
in rows 73, 75 and 78. Implement what the bundle supports and correct the record honestly.

1. **Row 69, digit slots and Backquote** (`run_keys.rs`, `editor/keys.rs`, `ui/stats.rs` comments/tests):
   - Stats block claims "three stat lines" in PARITY and `stats.rs:10-12`, but code/tests produce **five**
     (`fps/tick`, `units`, `bullets/draw`, `shots/hits/charges landed`, `infected/turned/set alight`).
     Correct the comment and PARITY text; assert five lines and the last two prefixes.
   - Bundle selects slots on physical `Digit[1-9]` codes (`1b:3`); ours matches text so keypad digits also
     select slots. Check Rune's `Key` event for a physical-code discriminator; if it exists, restrict to
     Digit codes and test a numpad digit does not change the selected slot. If Rune only exposes text, say
     so with lines and record the extra binding as a documented divergence instead of inventing state.
   - Backquote toggles stats only on Battle (`run_keys.rs:103-109`); bundle toggles in its one-screen app
     everywhere. Extend the Backquote toggle to Editor (and Result if the stats state exists there), test
     Backquote on `Screen::Editor` toggles `editor.debug_stats.open()`, and make sure the overlay renders
     where the bundle shows it (report if stats draw only in battle and why).
   - Remove the duplicate/dead digit branch in `editor/keys.rs` if the router handles it live, or reconcile
     both so there is one live path; stale citations in PARITY row 69 corrected.
2. **Row 73, draw/erase/wheel/C/Tab** (`editor/hint.rs`, `run_keys.rs`, `editor/keys.rs`):
   - Editor hint advertises "Space to pause" but the editor does not consume Space (`run_keys.rs:80-86`).
     Either consume Space in the editor as the hint says if that matches bundle's one-screen pause, or stop
     advertising Space in the editor hint; decide from the bundle `1b` hint and this app's screens, and
     add a test that the hint's keys are live (a Space event on Editor either pauses/consumes or the hint
     does not list it).
   - The Tab/digits/E/C arms in `editor/keys.rs:19-42` are dead behind `run_keys::chain` (which handles
     them first at `:113-145` and returns). Remove the dead duplicate arms (keep only undo/redo there, the
     one path actually reached) and add a test that the dead arms no longer claim Tab/digit/E/C.
   - Keypad-digit binding as in item 1.
   - Correct the stale bundle citation: `c3:6959-6969` is `eraseCircle`; wheel is `c3:9471-9477`, ring
     `:9704-9712`, drag paint/erase `:9663-9681`.
3. **Row 75, brush cursor ring** (`editor/cursor.rs`, `editor/mod.rs`, `theme.rs`, tests):
   - The bundle never assigns `--brush-color` (two CSS uses only), so its normal disc is black at 7% and
     its 1.5 px ring black at element opacity 0.8; erase ring `#d04a3a` also at 0.8. Ours tints the disc
     with the selected brush at 7%, strokes neutral `(0.12,0.12,0.14)` at 0.7 and erase at 0.9. Match the
     bundle's colours/alphas (black 7% disc, black ring at 0.8, erase red at 0.8) and update the test that
     pinned the tinted disc with dated attribution.
   - The bundle has `transition:opacity .12s`; check whether the cursor can fade in/out over 0.12 s in the
     per-frame renderer. If bounded, implement and test the alpha ramp; if not, report the missing fade
     with the renderer lines and record it.
4. **Row 78, determinism and 5000x600** (`sim/battle_tests_sim.rs`, PARITY):
   - Strengthen `determinism_1000` to compare full per-unit state after 1000 ticks (alive, pos, hp at
     least, plus any other snapshot the world exposes) rather than only sample count, result metric and
     `done`.
   - `bench_5000` is `#[ignore]` and only prints elapsed time; `docs/research/REPORT.md` makes no
     determinism or 5000x600 claim (only "determines" at line 33). Either make the benchmark a real
     checked test if it can run bounded in the suite (and say its measured time/assertion), or leave it an
     explicitly labelled ignored benchmark and correct the row to say exactly what is asserted vs
     measured. Do not invent a performance threshold without measuring it; `REPORT.md` citation must be
     removed or corrected. If the row remains an honest gap (not a bundle-parity requirement), set its
     status and text accurately and update buckets/counts with the audit's proposal.
5. **Stale citations and text** in rows 66, 68, 69, 72, 73, 74, 76, 77: apply the audit's proposed
   citations/precisions (e.g. row 72 only Command chords U/R/Cmd-Z/Shift-Cmd-Z/Cmd-Y, no Ctrl; row 70 store
   note; row 71 absence evidence; row 74 erase code `run_keys.rs:211-246` and recount at `world.rs:146-157`;
   row 77 palette in `theme/palette.rs:126-136`; row 76 constants at `chrome.rs:21-36,47-70`).

**Pinned behaviour / counts:** update `PARITY.md` rows 66–78 in both tables; if any row's status changes
from `match` to `differs` (e.g. row 78 if it stays a recorded gap), move it into section 3 with its bucket
label (`accepted divergence` / `accepted by the rule` / `deliberate addition`) and update the summary counts
and buckets; script-check them. Any changed behaviour gets a dated attribution in tests; no assertion
relaxed.Capture the cursor ring at 1× before/after if the lane can use the existing capture harness without
a GUI launch; if no state shows the cursor ring, report that a still cannot settle it and rely on tests.

## Proof

- Per item: fail-on-old demonstration where code changes (revert, show failure, restore) and production
  tests; citations corrected in both tables.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-ui-input-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md` after the edits.

## Rules

- Files you own: `src/run_keys.rs`, `src/editor/keys.rs`, `src/editor/hint.rs`, `src/editor/cursor.rs`,
  `src/editor/mod.rs`, `src/ui/stats.rs` (comments/tests), `src/ui/theme.rs` only if cursor colour belongs
  there, `src/sim/battle_tests_sim.rs`, their test modules, `PARITY.md` rows 66–78 and any matching
  section 3/summary lines. Do **not** touch `src/sim/` other files, `src/audio/**`, `src/battle/terrain*`,
  `src/visuals/**`, `tools/geom/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-ui-input-fixes.md`: each fix with before/after, fail-on-old proofs, any deferred
item with lines, row edits, bucket/count updates and scripted counts.
