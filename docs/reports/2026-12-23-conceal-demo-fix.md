# Fix the skeleton-boar demo stall under exact lurk conceal

Addendum to `docs/reports/2026-12-23-conceal-steam.md`. Branch `fix/conceal-steam`, one tree, no worktree. No commits, no pushes, no GUI. Bundle `docs/research/assets/c3e6031.pretty.js`.

## The failure

`demo::tests::the_skeleton_boar_scene_reaches_a_result_with_a_risen_boar_row` was red. `run_to_result` burned all 18000 frames and the round never declared a winner, so the state stayed `Battle` and no result card was built.

Reproduced directly with the one test, then measured with a temporary dump of the surviving units at the frame limit. Both teams' Necromancers were alive and `unseen = 60.0`, far from every enemy. The Necromancer declares `lurk: 60` (`c3:18344`), so conceal gives it a 60 px concealment radius. A searcher farther than that never notices it (`findNearest`, `c3:3423`), and the Necromancer's own `huntRange` is 0, so it never closes either. Each team therefore kept one unkillable last survivor and neither side could be wiped. The bundle's `watchRound` has no time limit (`:10443-10461`), so the reference would stall the same way. This is a fixture problem, not a port defect.

## The fix

One stroke added to the `scene_risen_beasts` field in `src/demo.rs`: a Mage on the left at `(18, 200.0, 240.0, 500.0)`.

The Mage declares `seesLurkers` (`:19169`). Acquisition for a seer reads `unseenBySeers`, which conceal captures before the lurk floor (`conceal.rs`, `c3:5999-6003`), so the Mage can target a lurking Necromancer even while it is concealed from everything else. It hunts the hidden Necromancers, kills them, and the round reaches a real result.

Nothing about conceal is weakened:

- `lurk`, `unseen` and the conceal pass are untouched; the fix uses the bundle's own seer rule.
- No test assertion was relaxed. `demo_tests.rs` is unchanged.
- No production behavior changed; the edit is confined to the demo fixture and its comments.

The round now ends on its own at 2725 ticks (about 45.4 s) with team 0 the winner, a live risen `Boar` (`risen_from = Some(8)`) and the risen Giant Zombie still on the field. The 60 s hold loop stops at `b.done`, after both raises, so the held scene and the played-out scene stay consistent.

The scene and hold comments were updated with the dated reason; the stale "ends at 32.55 s" line was replaced by the measured behavior.

## Tests and results

Targeted, foreground, raw output read directly. No piped test output.

- `cargo test --lib demo::tests`: 17 passed, including `the_risen_beasts_scene_publishes_an_undead_beast_and_giant` and `the_skeleton_boar_scene_reaches_a_result_with_a_risen_boar_row`.
- `cargo test --lib app_view::tests`: 3 passed.
- `cargo test --lib conceal`: 12 passed.
- `cargo test --lib risen`: 28 passed, including the scene-backed `risen_arms`, `risen_eyes` and `raise_body_tests` checks.
- `cargo test --lib raise_body`: 6 passed.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: zero warnings.

## Files changed

- `src/demo.rs`: one Mage stroke in `scene_risen_beasts`, plus the dated comments.
- `docs/reports/2026-12-23-conceal-demo-fix.md`: this report.

No other file touched. No banned tools, no background shells, no full gate.
