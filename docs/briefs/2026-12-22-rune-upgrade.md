# Pin latest Rune and migrate build

Upgrade `rune` to the latest upstream rev and remove obsolete vendor patches per `docs/reports/2026-12-22-rune-upgrade-audit.md`. Work on branch `chore/rune-latest` (base freshly merged main after bug fixes) — do not touch uncommitted unrelated files, HUD report, crops, or existing reports/briefs.

## Required work

1. Verify latest upstream HEAD with `git ls-remote https://github.com/anomalyco/rune.git HEAD` (read-only network). Use that rev in `Cargo.toml`, not a stale earlier one. Check `Cargo.toml`/`Cargo.lock`/scripts/CI for any Rune pin references.
2. Remove the `[patch.crates-io]` entries for winit/sctk-adwaita/parley_engine/accesskit_* (upstream latest has no such deps; audit confirmed). First remove patch entries with vendor dirs still on disk; once build compiles, delete the now-unused `vendor/` directories (including stale `vendor/naga`, `vendor/wgpu-hal`) and re-verify. Do not run `cargo clean`; do not delete target.
3. Update `Cargo.lock` for the new git rev (cargo check/update run in this repo is authorised for this migration). Do not upgrade global Rust toolchain; local rustc 1.99.0 vs upstream toolchain 1.99.1 — if compile genuinely fails on 1.99.0, report exact error/blocker instead of changing global toolchain.
4. Build foreground and fix all compile errors/API changes across `src/` and tests. Audit says public API mostly unchanged, but verify actual errors; follow existing code style, keep every changed/new file <=200 lines (do not reorder unrelated lines), and preserve behavior. If `App`/launch APIs changed, port exactly; no workarounds/downgrades. Do not ignore warnings; `cargo check --all-targets`/`cargo build` should be warning-free for touched code as before.
5. Run foreground `cargo fmt --check`, `cargo check --all-targets`, and targeted determinism/smoke tests as compile allows; do not run full gate/scripts/gate.sh (coordinator runs full gate + CI). No background shells/commits/pushes.
6. New report `docs/reports/2026-12-22-rune-upgrade.md` with exact old/new rev, list of removed patches/vendor dirs, compile errors fixed by file, tests/check results, warnings, exact `wc -l` if any source lines added, changed files, remaining blockers/full gate left to coordinator. If migration cannot compile due to a real blocker, stop and report exact errors and what remains untouched; do not revert silently.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
