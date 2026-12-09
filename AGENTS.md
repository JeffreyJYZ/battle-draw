# battle-draw

Rust + Rune reimplementation of neal.fun/battle-draw. Public at https://github.com/JeffreyJYZ/battle-draw.

## Rules for this repo

- **Merge on green without asking** (user, 2026-12-07): when a PR here has a green CI run, approve and squash-merge it as the owner. No per-PR confirmation. Publishing, tagging and release builds still need an explicit yes.
- **One tree, one target**: work in the checkout, never a worktree per lane, never a second `target/`. The repo's `target/` is 27 GiB; duplicating it has already filled the disk twice.
- **No GUI launch from an agent**: every launch steals focus. Verification is `cargo test`, `--demo`, and the view-tree dump. `tools/capture.sh` exists but is opt-in by the user only.
- **Never run `git reset`/`checkout`/`stash`/`clean`** in this checkout while lanes are live; one lane already reverted another's files that way.
- **Rune is a git dependency pinned by rev**, and the nine patched crates are vendored under `vendor/` because `rune-text` needs `parley_engine`'s `line-dictionaries` feature. Do not remove those patches to "clean up"; the build fails.
- **The reference bundle is the authority**, not our tests: `docs/research/` in this repo holds the pretty-printed bundles, extracted data, screenshots and the parity notes. A passing test proves our behaviour is stable, not that it matches. `docs/research/` is gitignored because it contains the original site's code and screenshots.
- **No original assets**: geometry is generated from the bundle's SDF definitions, audio is synthesised, and only the Luckiest Guy font is bundled, under its Apache-2.0 licence.
- **Parity means feature-complete, not byte-exact** (user, 2026-12-08): where our implementation differs from the reference but is at least as good, keep ours and record the choice; do not spend waves on byte-identical surfacing, hidden state or shader-exact pixels.
- **One rune window has one state type**: build a handler-bearing sub-view with the window's own state, never `Cx::retype`; `EditorState` aliases `AppState` (editor fields via `Deref`), and a retyped handler panics at dispatch.
- **The sample bank, the unpublished pose channels and the Frog are accepted divergences** (user, 2026-12-08): they ship documented in README and PARITY.md rather than pursued further.
- **The agent looks at the UI itself, every UI wave**: lanes cannot see images, but a capture can be taken of the running window without activating it (`swift` window id plus `screencapture -l`), and reading it against `docs/research/screens/` is the only check that catches blobs, wrong glyphs and washed-out art. A numeric coverage test missed all three.
- **A lane launches the app only with `RUNE_OPEN_INACTIVE=1`** (user, 2026-12-08, measured the same day: frontmost `ghostty` before and after, app running): that flag leaves focus where it is, and a plain `cargo run` is what stole focus in every earlier incident. Never launch without it, and never describe an activating launch as a non-activating capture.
- **Every dispatch brief is written to `docs/briefs/<date>-<topic>.md` before the lane starts** (user, 2026-12-09): an inline brief dies with the dispatch and cannot be re-sent or reviewed, and a moved or killed lane loses the task with it. Briefs are committed, so they carry repository-relative paths only, never an absolute home directory.
- **Every lane keeps the shared tree compiling, because `cargo test` compiles the whole target** (measured 2026-12-09): one lane's half-written `src/ui/hit_tests.rs` blocked three others from running anything, so a lane that leaves a file broken blocks the repo, not just itself. Write new test modules complete, or keep them out of `mod.rs` until they compile; a lane that cannot compile reports it and carries on, never sleeps and polls.
- **Local reference material lives in `docs/research/`, gitignored** (user, 2026-12-09): the bundle, extracted data, screenshots and the historical brief archive are not ours to publish, while the six root documents stay at the root so GitHub renders them.
