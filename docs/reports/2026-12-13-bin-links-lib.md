# 2026-12-13 — the binary links the library

## What changed

`src/main.rs` no longer re-declares the crate. Deleted from the binary root:

- the fifteen `mod` declarations (`app`, `app_geometry`, `audio`, `battle`, `data`, `demo`,
  `demo_rows`, `dev`, `editor`, `prefs`, `run`, `sim`, `types`, `ui`, `visuals`),
- the duplicate `#[cfg(test)] mod test_alloc` (the library already declares it),
- the local `W`/`H` constants (the library's identical `pub const W`/`H` in `src/lib.rs` are
  what the library modules now read, as they always did inside the lib copy),
- `#![allow(dead_code, unused_imports)]` and its comment.

The binary now imports the library by crate name:

```rust
use battle_draw::{app, demo, run, ui};
#[cfg(test)]
use battle_draw::{dev, types};
use rune::{App, AppSpec, Cx, El};
```

`dev` and `types` are test-only imports: the two bin test modules (`launch_tests`,
`input_tests`) reach them as `crate::dev` / `crate::types`, and a non-test build must not
carry them as unused.

No library widening was needed. `src/lib.rs` already declares every module `pub`, and every
item `main` uses was already `pub`: `app::AppState::new`, `app::view`, `run::poll`,
`run::on_key`, the `demo::scene_*` fns, `demo::Launch::{parse, window_screen}`,
`demo::SnapState::from_str`, `demo::{run, run_play, window_state, WINDOW_TITLE, WINDOW_SIZE}`,
`ui::theme::FONTS`, `ui::topbar::window_titlebar`, and through `AppState` the public
`editor.debug_stats.record_drawn`. `src/lib.rs` is unchanged.

`Cargo.toml` gained explicit targets (behaviour identical to autodiscovery):

```toml
[lib]
name = "battle_draw"
path = "src/lib.rs"

[[bin]]
name = "battle-draw"
path = "src/main.rs"
```

The `wgpu-hal`/`naga` patch removals in the same file pre-date this lane; they are not part
of this change.

## Proof the crate compiles once

After `touch src/lib.rs`, a verbose build shows one `Compiling battle-draw` line and two
rustc invocations: the lib from `src/lib.rs` (the whole module tree, once) and the bin from
`src/main.rs` only, linking the lib.

```
$ touch src/lib.rs && time nice -n 20 env CARGO_BUILD_JOBS=2 cargo build -v > /tmp/bd-bin-lib-build.log 2>&1
  51.29s user 5.20s system 237% cpu 23.798 total
$ rg -n 'rustc --crate-name battle_draw' /tmp/bd-bin-lib-build.log
237: Running `sccache rustc --crate-name battle_draw … src/lib.rs … --crate-type lib …`
238: Running `sccache rustc --crate-name battle_draw … src/main.rs … --crate-type bin …`
```

Before this change the second invocation also carried the full module tree, so every module
compiled twice per build.

## Proof no warning returns

`cargo build` (above) is warning-free: `rg '^warning' /tmp/bd-bin-lib-build.log` prints
nothing and exits 1. The first lines of `src/main.rs` carry no allow attribute:

```
//! Battle Draw.

use battle_draw::{app, demo, run, ui};
#[cfg(test)]
use battle_draw::{dev, types};
use rune::{App, AppSpec, Cx, El};

fn view(s: &app::AppState, cx: &mut Cx<app::AppState>) -> El {
    app::view(s, cx)
}
```

Remaining warnings in the gate log are not from this split and pre-date it: four clippy
warnings (`demo.rs` redundant closure and `from_str`, `palette.rs` int-plus-one, one
question-mark block) and two lib-test unused imports (`src/editor/chrome.rs` `dump`,
`src/ui/palette/tooltip.rs` `super::*`, the palette lane's new file). No warning names
`src/main.rs`, `src/lib.rs` or `Cargo.toml`.

## Test conservation: no test stopped running

The bin suite went from 1274 tests to 39. That is duplicate copies disappearing, not tests:
the old bin re-declared every module, so it compiled and ran a second copy of the entire
lib suite. Distinct test names prove it. Commands (each `--list` run compiles the named
target and prints its tests without running them):

```
# before: old main.rs restored temporarily from git, listed, then this lane's main.rs
# restored byte-identical (sha256 verified before and after)
cargo test --bin battle-draw -- --list   # old bin, from HEAD:src/main.rs
cargo test --lib -- --list               # lib, after
cargo test --bin battle-draw -- --list   # bin, after
```

Name-set results (leaf names extracted by stripping the `: test` suffix, sorted):

| set | distinct tests |
| --- | --- |
| old bin (`HEAD` main.rs, full `mod` list) | 1291 |
| new lib | 1252 (1235 passed + 17 ignored) |
| new bin | 39 |
| new lib ∪ new bin | 1291 |

- Old events 2509 passed (lib 1235 + bin 1274) double-counted the 1235 lib tests that the
  old bin ran a second time. Distinct tests before and after are both 1291.
- `new bin − old bin` is empty: all 39 current bin tests (4 `launch_tests`, 35
  `input_tests`) already ran in the old bin target.
- `old bin − new lib` is 48: those same 39 bin-only tests, plus 9 `ui::pills` tests whose
  module paths gained a submodule segment (`toggle::`, `stepper_press::`,
  `stepper_geometry::`) when the pills lane restructured that file during this session.
  The 9 old-only and 9 new-only names have identical leaf names (leaf-set diff is empty
  both ways), so they moved, they did not vanish.
- No test that ran before this change fails to run after it. The only reduction is the
  removed second execution of the lib suite inside the bin target, which is the defect this
  lane exists to remove.

## Gate

```
start=$(date +%s); nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-bin-lib-gate.log 2>&1; rc=$?
GATE_EXIT=0
WALL_SECONDS=473
test result: ok. 1235 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 321.96s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 132.77s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Against the warning-pass gate (lib 277.67s, bin 245.38s): the bin suite time fell from
245.38s to 132.77s because it no longer recompiles and reruns the lib suite. The lib line
rose with tree growth and two sibling lanes running beside the gate.

## App still starts

```
$ RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/bin-links-lib.png --settle --snap-state=drawn
rune: 1 frames at 60 fps, gpu init 20.6 ms, first frame 52.97 ms, 82475 instances
SNAP_EXIT=0
```

Exit 0, and the capture shows the drawn scene rendering (both squads on the field, START
button, palette). No behaviour change: same window, scenes and flags; `main()` logic is
unchanged apart from the import source.
