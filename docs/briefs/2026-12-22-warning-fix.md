# Remove known unnecessary-parentheses warning

Fix the compiler warning the user flagged in `src/sim/peel_pool.rs:80`:

`((px - ax - l * f).hypot(py - ay - h * f))` -> `(px - ax - l * f).hypot(py - ay - h * f)`.

Also remove the temporary note in `AGENTS.md` about leaving this warning unfixed only if it is safe (repo AGENTS only; do not touch global AGENTS). Verify `cargo build` has no warnings from this file and targeted `cargo test --lib peel_pool` passes foreground; `cargo fmt --check` clean. No full gate, no commits/pushes, no unrelated edits. Report file changes and exact results in final message (no separate report file required).

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
