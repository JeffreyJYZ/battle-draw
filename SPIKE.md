# Battle Draw spike

Scaffold copied from `/Users/jyz/dev/apps/pretty-calc-rune` (entry point `rune::run(AppSpec)`, `poll`, canvas usage) and framework snapshot `/Users/jyz/dev/experiments/rune-dev-snapshot` rev a990f2b.

Canvas API: `rune::canvas(Shape)` with `Shape::new().view_box(w,h).rect([x,y,w,h], color)`; `crates/rune/src/el.rs:551`, `crates/rune-core/src/shape.rs:196,246,425`.

Measured fps at 5000 units: ~300 fps (HUD), frame cpu ~9 ms.
At 2000 units: not separately sustained; headless frame cpu ~11.6 ms.

Clean build time: 42 s.
Binary size: 171 MB (debug).
Target size: 5.0 GB.
Launch command: `BATTLE_DRAW_UNITS=5000 ./target/debug/battle-draw`.

Blocked by: GUI frames only while requesting poll manually; `request_poll()` each frame keeps animation alive but logs MAX_POLL_ROUNDS.