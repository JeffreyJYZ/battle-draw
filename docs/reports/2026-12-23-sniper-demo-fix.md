# Sniper demo stall: root cause and verification

Date 2026-12-23. Branch `fix/sniper-grenadier` at `6a538d7`, one shared tree. Bundle
`docs/research/assets/c3e6031.pretty.js`. This is an addendum to
`docs/reports/2026-12-23-sniper-grenadier-fixes.md`, not a replacement.

## Regressions confirmed

At `6a538d7`, before any fixture change, all three failed:

- `demo::tests::both_modes_complete`: `DEMO FAILED mode=team seed=1 no result in 18000 frames`.
- `demo::tests::the_window_demo_holds_on_the_result_screen`: `DEMO-WINDOW no result in 18000 frames; holding the last frame`, then `not held on the result` (left `Battle`, right `Result`).
- `app::app_view::tests::the_1440_left_edge_mark_is_field_content_not_a_ui_element`: `SCENE result: no outcome in 18000 frames`, then `no card`.

All three share one drawing and one seed: `demo_state(true)` for the two demo tests and
`scene_result` -> `push_demo_drawing` for the app view test.

## Root cause: exact holds-ground behaviour plus a drawing gap, not a port defect

A temporary diagnostic test (added to `demo_tests.rs`, run with `--nocapture`, then removed
in the same turn) ticked the seeded team battle and printed the survivors every 3600 frames:

- Frame 3600 (60 s): every Soldier on both sides is dead. 18 Snipers remain: team 0 spans
  x 255 to 372, team 1 spans x 879 to 1037. The nearest opposing pair is 507 px apart.
  Every Sniper has `state=0` (Idle) and `target=None`.
- Frames 7200, 10800 and 14400: byte-identical positions, states and targets. Nothing moves
  again, so the round can never reach a winner.

507 px is outside both the 500 px Sniper sight range and the 450 px engage range, so no
Sniper ever acquires. The bundle explains the rest:

- `:6055-6059`: sight is `sightRange`, or `alertSightRange` when the state is not Idle or
  the cohort alarm is live. A Sniper's values are 500 and 500.
- `:12893`: the target branch only fires when the target is inside the weapon range gate.
  With a target outside range, a holds-ground body goes `Alert` and holds there
  (`:12898-12901`), it never walks the target down.
- `:12918-12942`: with no target, a holds-ground body runs the group-contact reaction; when
  that declines it clears cover, writes `Idle` and applies the magazine reload gate. It
  never advances on the enemy centroid.

So targetless Snipers staying put is the bundle's own behaviour, and the port now matches
it after `6a538d7`. The drawing was the defect: two Sniper ranks 520 px apart could not see
each other once the Soldier melee ended, and nothing else was left to close the gap.

## Fix present in the tree (authored by a concurrent lane, not by this one)

`src/demo.rs` now places the two Sniper rows at x 360-500 and x 700-840 (was x 240-380 and
x 900-1040) in `demo_state` and in `push_demo_drawing`, with dated comments explaining the
sight-range requirement. The inner edges are about 200 px apart, well inside the 450 px
engage range, so the ranks acquire each other before and after the Soldier melee.

Those edits were made by a concurrently running subagent (`ses_d5f062364ffe4ITV2TWd0wzH3e`,
working from `docs/briefs/2026-12-23-sniper-grenadier-fixes.md`) in the same shared tree
between 12:06:29 and 12:06:50 SGT. This lane made no edit to `src/demo.rs`: two writers on
one file is the collision this repo forbids, so this lane only investigated and verified.
`scene_paused`, `scene_drawn`, `SnapState::Drawn` and `app_view_tests::result_state` still
carry the old Sniper coordinates. None of them runs a team battle to a result
(editor captures, and a hand-built outcome), so none is a regression, but the brief asked
for every copy consistent and that decision is the coordinator's to confirm.

## Verification of the current tree

Run raw, foreground, in this session:

- `cargo test --lib demo::tests`: 18 passed, 0 failed.
- `cargo test --lib app::app_view::tests`: 3 passed, 0 failed.
- `cargo test --lib hold_alert`: 10 passed, 0 failed.
- `cargo fmt --check`: clean, exit 0.

No production behaviour changed in this work, so no fail-on-old run applies: the change is
a test fixture's stroke placement. `PARITY.md` needs no update for the same reason.

## Duplicate dispatch

Two lanes were running the same regression in one checkout at once. Per the one-writer
rule this lane left `src/demo.rs` and the other lane's report untouched, removed its own
temporary diagnostic, and reports the overlap rather than duplicating the fix.
