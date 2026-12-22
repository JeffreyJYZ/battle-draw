# Rune latest pin upgrade audit (read-only)

Date: 2026-12-22. Repo HEAD `273a562`. No code/Cargo/vendor changes made.

## Scope and findings

- Current pin: `rune = { git = "https://github.com/anomalyco/rune", rev = "a990f2b9ad5f2644a9b69ee7c245f4829a0343c5" }` (2026-12-06).
- Target rev from brief: `591bc516d500b169855c176a50eab40f38c11dec` (2026-12-22, +5083 commits). Upstream HEAD now `1a20250dbe4718566e7234cde97eb3e37637badf`; use the cited rev unless a newer one is requested.
- Toolchain: both revs pin Rust `1.99.1` (`rust-toolchain.toml`), edition 2024. No MSRV change.
- Upstream is now a large workspace (848-line root `Cargo.toml`) with crate splits (`rune-window`, `rune-gpu`, `rune-text`, `rune-host`, `rune-runtime`, etc.) and no `winit`, `wgpu`, `parley`, or `sctk-adwaita` dependencies. `rune` still re-exports `App`, `AppSpec`, `Cx`, `El`, `Shape`, `Color`, `Tx`, `Runtime`, `Env`, etc. under `full-runtime` (default), so the public surface is broadly compatible but launch APIs changed (`rune::run(AppSpec...)` pattern in upstream examples vs this app's `App::new(...).init(...).run()`).

## Vendor patches

Cargo.toml `[patch.crates-io]` lists 7 crates, not 9:

- `winit`, `sctk-adwaita`, `parley_engine`, `accesskit_macos`, `accesskit_windows`, `accesskit_atspi_common`, `accesskit_unix`.
- `vendor/naga` and `vendor/wgpu-hal` exist but are not referenced in Cargo.toml and produce `patch ... was not used` warnings (stale leftovers; safe to delete).

Upstream at target rev has no `[patch]` section and no `winit`/`wgpu`/`parley`/`sctk-adwaita` dependencies, so all 7 listed patches are likely obsolete. Recommended: remove every patch entry and vendor dir, then build; reintroduce a patch only if a specific upstream regression is proven.

Patch purposes inferred from `.cargo_vcs_info.json` and Cargo.toml comments:

- `parley_engine`: extra `line-dictionaries` feature for CJK/Thai line breaking. Obsolete upstream (parley removed; text now `rune-text`).
- `winit`: Wayland CSD / input fixes. Obsolete (upstream uses `rune-window`).
- `sctk-adwaita`: client-side headerbar title rendering. Obsolete (upstream renders its own GPU headerbar; `wayland-csd-title` is now a no-op).
- `accesskit_*`: platform accessibility adapter fixes. Versions match upstream's direct deps (`0.27.2`/`0.35.2`/`0.24.1`/`0.21.1`); patches may be unnecessary now.

## Rune API usage in src/

- 208 files reference `rune::`; main surfaces: `Color`/`color` (129), `Shape`/`shape` (252), `Tx` (24), `Runtime` (14), `Cx` (8), `Env`, `Key`/`KeyEvent`/`Mods`, `PointerButton`/`PointerEvent`/`WheelEvent`, `Drag`, `Phase`, `Cursor`, `LineCap`, `TextStyle`, `Transition`, `Curve`, `Easing`, `ScrollSpec`, `ElementInfo`, `prefs`, `canvas`, `col`, `el`, `row`, `text`.
- `Runtime::new` (40 sites), `Runtime::instances` (2), `Runtime::state`, `Runtime::wheel`, `Runtime::live_only_events`.
- Launch path (`src/main.rs`): `App::new(app_spec())`, `.on_frame_drawn(...)`, `.titlebar(...)`, `app.cpu_first(CpuFirst::Only)`, `app.init(...).run()`, `app.run()`. These are the highest-risk migration points; upstream examples use `rune::run(AppSpec { ... })`.
- `AppSpec` fields used: `poll`, `on_key`, `scenes`, `fonts`, `families`, plus `AppSpec::new(title, size, state_ctor, view)`.
- `CpuFirst` exists in both; semantics may differ.
- Tests use `Env { system_dark, scale }` and `Runtime::new(state, view, size, env)`.

## Expected compile-fix groups (estimated)

1. `src/main.rs` launch wiring: replace `App::new(...)...run()` with upstream `rune::run(AppSpec {...})`; port `on_frame_drawn`, `titlebar`, `cpu_first`, `init` behaviors (may require `AppSpec` fields or builder methods).
2. Window/titlebar: `.titlebar(ui::topbar::window_titlebar())` may be renamed/replaced by desktop-shell/titlebar APIs.
3. Frame/instance observability: `rt.instances.len()` and `Runtime::instances` may have moved/renamed.
4. Shape/text/color APIs: mostly stable names (`Shape`, `Color`, `Tx`, `TextStyle`) but submodules (`rune::shape::Op`, `FillRule`, `Path`, `Gradient`) and `rune::text` may have moved.
5. Input events: `KeyEvent`, `Mods`, `PointerButton`, `PointerEvent`, `WheelEvent`, `Drag`, `Phase` paths may have changed.
6. Runtime/test helpers: `Runtime::new`, `frame`, `presented`, `find`, `pointer_down/up`, `state` may have signature changes.
7. `prefs::Prefs` and `rune::prefs` module path may have moved.
8. `Env` fields (`system_dark`, `scale`) may have changed.

## Upgrade steps

1. Update `Cargo.toml` line 32 to target rev; remove all 7 `[patch.crates-io]` entries and delete `vendor/` (or keep temporarily and remove after green).
2. Delete stale `vendor/naga`, `vendor/wgpu-hal` (already unused).
3. Run `cargo update -p rune` only in a scratch clone or after backup; do not run in repo until approved. Here: do not run at all per task.
4. First build will surface API errors; fix by group above.
5. Re-add a vendor patch only if a specific upstream crate is broken and cannot be avoided.
6. Run gate: `cargo fmt --check`, `cargo clippy`, `cargo test`, `cargo build --release` (matches `scripts/gate.sh` and CI).
7. CI runs on ubuntu-latest with `dtolnay/rust-toolchain@stable` (Rust 1.99.1 via toolchain file) and `cargo test` plus a termination-tick test.

## Verification

- `scripts/gate.sh` (fmt check, clippy, test, release build) is the local gate; CI adds `cargo test --lib sim::robustness_tests::battles_terminate -- --nocapture`.
- No GUI launch; use `--demo`, view-tree dumps, and tests only.

## Risks

- Very large migration (5083 commits, crate restructuring); expect many compile errors and possible API renames not visible from docs.
- Target size and build time: upstream is much larger; `target/` already 27 GiB cold and grew to 79 GiB after gate runs; avoid duplicate targets.
- Network access required for git deps; no proxy changes allowed.
- Vendor deletion is irreversible-ish but recoverable from git; keep in a separate commit/branch if possible.
- `parley_engine`/`winit` removals may affect text layout and windowing behavior; visual parity must be re-checked via captures/tests.

## Assumptions to flag

- Brief says "nine patched crates"; actually seven are patched, two are stale unused.
- Brief's HEAD rev (`591bc516...`) is valid (confirmed via GitHub API) but upstream HEAD moved to `1a20250...`; using the cited rev is fine.
- AGENTS.md claim that Rune is pinned and patched is accurate; "one rune window has one state type" and `Cx::retype` warning remain relevant (upstream still has `retype`? not verified; check during migration).
- No `rust-version` field in workspace beyond toolchain pin; MSRV not declared in Cargo.toml.

## Suggested split

- Lane A: Cargo.toml rev + vendor removal + first `cargo check` error list.
- Lane B: `src/main.rs` launch wiring + window titlebar.
- Lane C: shape/text/color/input API fixes (mechanical, many files).
- Lane D: runtime/test helpers + prefs.
- Lane E: gate, clippy, fmt, capture verification.
## Follow-up verification (latest upstream HEAD)

- Verified upstream HEAD: `1a20250dbe4718566e7234cde97eb3e37637badf` (`git ls-remote ... HEAD`).
- Toolchain: upstream `rust-toolchain.toml` = `1.99.1`; local rustc/cargo = `1.99.0` (2026-09-28 / 2026-08-27). Minor patch mismatch; install 1.99.1 before upgrading.
- Shallow clone inspected at `$TMPDIR/rune-head` (read-only; no build).

### Exact upstream replacements (mechanical)

- Launch: `rune::App::new(spec)` still exists; `App::titlebar(Titlebar)`, `App::cpu_first(CpuFirst)`, `App::on_frame_drawn(FnMut(&Runtime))`, `App::on_ready(...)`, `App::init(...)`, `App::run()` all exist. Battle-draw calls can remain structurally: `App::new(app_spec()).on_frame_drawn(...).titlebar(...)` then `app.init(...).run()` or `app.run()`.
- `AppSpec::new(title, size, init, view)` unchanged; fields `poll`, `on_key`, `scenes`, `fonts`, `families` still present.
- `Runtime::new(state, view, viewport, env)` unchanged; `Runtime::instances`, `Runtime::state`, `Runtime::wheel` present.
- `CpuFirst` variants: `Auto`, `Gpu`, `Only`, `Off` (battle-draw uses `Only`).
- `Env` still has `system_dark`/`scale` (used in tests).
- `prefs` is re-exported from `rune_core` as `rune::prefs`, so `rune::prefs::Prefs` still works.
- `Shape`, `Color`, `TextStyle`, `Tx`, `Cx`, `El`, `Key`/`KeyEvent`/`Mods`, `PointerButton`/`PointerEvent`/`WheelEvent`, `Drag`, `Phase`, `Cursor`, `LineCap`, `Transition`, `Curve`, `Easing`, `ScrollSpec`, `ElementInfo` all still present.
- `on_frame_drawn` signature unchanged: `FnMut(&Runtime<T>)`.

### Vendor patches (confirmed unnecessary upstream)

Upstream has no `[patch]` section and no `winit`/`wgpu`/`parley`/`sctk-adwaita` deps. Remove all 7 patched entries and their vendor dirs. `vendor/naga` and `vendor/wgpu-hal` are already unused (warnings). AccessKit versions match upstream direct deps.

### File-by-file migration estimate

Mechanical (low risk, many files):
- `src/main.rs` launch wiring (App::new/titlebar/cpu_first/on_frame_drawn/init/run) — semantic-ish but API names exist.
- `src/prefs.rs` — only `rune::prefs::Prefs` import; should compile unchanged.
- Shape/text/color/input paths — mostly unchanged; verify `rune::shape::*` submodules (`Op`, `FillRule`, `Path`, `Gradient`) and `rune::text`.

Semantic (medium/high risk):
- `src/app.rs` / `src/run.rs` if they use `App` handle APIs not checked here.
- Tests using `Runtime::new`, `frame`, `presented`, `find`, pointer helpers — verify signatures.
- `Runtime::instances` observability in `src/main.rs` and `src/ui/stats.rs`.

Difficulty: large migration but mostly mechanical; estimated 1-3 days for a lane, with visual verification via captures/tests. No cargo build performed here.
