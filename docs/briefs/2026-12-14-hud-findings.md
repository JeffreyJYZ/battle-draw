# 2026-12-14 — the HUD's four findings, ready to dispatch

Written from `docs/reports/2026-12-14-hud-pass.md`, which is the coordinator's reading of five 1280×720
captures. Each item below is a separate lane; the first two share `hud/panel.rs` and must not run together.

## A. The expanded counts panel has 15 points of bottom margin

**Finding.** With eight rows and `Show less`, the panel's bottom edge lands about 15 pt from the viewport
bottom (`1x-counts-eight-expanded.png`). It fits at 1280×720 with nothing to spare, so one more brush per
side — or a longer localisation — clips it.

**Do.** Make the panel's height honest rather than hopeful: it is bottom-pinned, so either give it a
maximum height with the same fold the reference uses when rows exceed it, or bound the row count the
scene can produce and prove the worst case fits. Do not shrink type or padding.

**Proof.** A test at 1280×720 with the largest row count the app can reach (every brush in a category, and
the union of both teams in team mode) asserting the panel's top edge stays inside the viewport with a
stated minimum margin, and that no row is clipped. The test drives the real panel builder.

## B. The trees sit about five points off the team panel

**Finding.** In `1x-team-paused.png` the bottom-left trees' nearest trunk ends about 5 pt above the team
panel's rounded corner. Nothing overlaps at 1280×720, but the panel is taller in team mode and the gap is
one row away from closing.

**Do.** Decide the relationship and encode it: either the panel reserves that corner from the terrain
layer, or the margin is a stated number the panel guarantees. Prefer the smallest change that makes the
guarantee testable.

**Proof.** A test that the team panel's rect and the painted terrain's bottom-left extent do not intersect
within a stated margin, at 1280×720 and at the narrowest swept width, driven by real builders rather than
constants copied into the test.

## C. `Show less` reads as text, not a control

**Finding.** The fold's expanded state prints plain text where every other control in the app is a shape
(`1x-counts-eight-expanded.png`). It works; it does not look pressable.

**Do.** Give it the app's control language — the same treatment the history pair and the strip use — and
keep its size, so a crowded panel does not grow. If the reference's own fold is text, say so and record the
divergence rather than changing it.

**Proof.** A test that the fold's painted ink and its cursor state match the control language used
elsewhere (compare against a known control's tokens), plus a capture at 1× showing both states.

## D. No scene folds a team panel

**Finding.** The two-column panel gained a fold when the merged one had it, and no scene puts `+N more` on
a team battle, so whether opening it reflows both columns or only one has never been photographed or
tested.

**Do.** Add the scene (`src/demo.rs`, `SnapState`, registered in `src/main.rs`) — a team round with more
brushes per side than the fold allows — and make the fold's expanded state the captured one.

**Proof.** A test that the expanded team panel shows every brush under **both** columns, that the row
counts match the sim's units per side, and that the panel still fits the viewport. Then a 1× capture.

---

Each lane: `cargo fmt` then `cargo fmt --check` before finishing; one gate, unpiped, to its own log;
`rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3; never pipe a test through `tail`; never
wait on a background shell with `sleep`; no commits, no pushes. Judge every visual claim at 1× from a debug
binary newer than its sources — never the release binary, which hangs on `--snap`.
