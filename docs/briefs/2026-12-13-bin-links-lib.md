# 2026-12-13 — the binary should link the library, not compile it twice

## Why

`src/main.rs` opens with a `mod` list that re-declares every module the library already has:

```rust
mod app;
mod app_geometry;
mod audio;
mod battle;
mod data;
mod demo;
…
```

So every build compiles the whole crate **twice**, and the binary's copy cannot see what the
library publishes: the warning pass had to put `#![allow(dead_code, unused_imports)]` at the top of
`main.rs` because re-exports, test-only helpers and lib-public items all read as dead in the second
copy. That blanket allow is now hiding whatever the next genuinely dead thing is, and the gate pays
a full second compilation for the privilege.

## What to do

Make the binary depend on the library:

1. `src/main.rs` keeps `fn main()` and whatever it truly needs from the crate, and gets its items
   with `use battle_draw::…` instead of `mod …`.
2. Widen the library's exports only as far as `main` actually needs — `pub use` re-exports are
   fine, a glob is not; each widened item should be one the binary uses.
3. Delete `#![allow(dead_code, unused_imports)]` from `main.rs`. If a warning survives that the
   library does not have, it is telling you a real gap in the split — fix that, do not re-suppress.
4. Keep `Cargo.toml` honest: one `lib` target and one `bin` target pointing at `src/main.rs`, with
   the binary depending on the library target rather than on a copy of its sources.

## Proof

- `cargo build` compiles the crate's modules **once**: say how you proved it (the build log should
  show each module's compilation only under the lib, and the wall time should drop).
- `rg '^warning' build.log` prints nothing, with no blanket allow in `main.rs` — show the file's
  first ten lines as evidence.
- The app still starts and a snap still renders: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw
  --snap docs/research/captures/2026-12-13/bin-links-lib.png --settle --snap-state=drawn`.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-bin-lib-gate.log 2>&1`. Report `GATE_EXIT`, both `test result:` lines, and the gate's
  wall time against the last one.

## Rules

- Files you own: `src/main.rs`, `Cargo.toml`, and the library's re-export surface (`src/lib.rs`
  and any `pub use` it needs). Do not touch `src/ui/pills.rs`, `src/ui/palette.rs` or anything
  under `src/ui/palette/` — other lanes are in those.
- No behaviour change: same window, same scenes, same flags.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-bin-links-lib.md`: the module list that went away, what the binary imports
now, the compile-time difference, the surviving warnings (should be none), and the gate numbers.
