# Rune latest pin upgrade audit (read-only)

User wants Rune pinned to the latest upstream revision with best practices. Current `Cargo.toml:32` pins `rune = { git = "https://github.com/anomalyco/rune", rev = "a990f2b9ad5f2644a9b69ee7c245f4829a0343c5" }`; upstream HEAD measured 2026-12-22 is `591bc516d500b169855c176a50eab40f38c11dec` (+5083 commits). Nine patched crates are vendored under `vendor/`.

## Required findings

- Inspect `Cargo.toml` `[patch]` sections, all `vendor/` dirs (sizes/diffs vs their upstream crates if possible), `Cargo.lock`, `.cargo/config` if any, CI workflows, and every Rune API usage in `src/` that could break on upgrade. Identify why each vendored crate is patched and how to port patches to latest Rune (e.g. `rune-text` needs `parley_engine` `line-dictionaries`; parley/wgpu/winit/accesskit patches).
- Check upstream repository current `Cargo.toml`/patch needs and release/API changes between `a990f2b9` and `591bc516` that affect this app (breaking API renames, feature flags, Rust MSRV, rune window/state/types/pPg/Shape APIs, `Cx::retype` etc.). You may use read-only `git ls-remote`/GitHub API or `git` clone to a temp path under `$TMPDIR` if needed but do not build/install in repo or run cargo update; do not modify repo. Do not use GUI.
- Propose exact upgrade steps: new rev string, which vendored patches must be updated/removed/kept, expected compile fix list (group by file), how to verify (cargo check targeted, tests, gate command from repo docs/CI), risks (large API migration, target size, network, MSRV/toolchain). Estimate bounded work and split into steps/lanes if massive. Flag report/AGENTS assumptions.
- Record current `scripts/gate.sh`/CI commands and whether `cargo fmt`/clippy/fail-on-old patterns apply.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `273a562`.
- Do not modify production code, tests, Cargo files, vendor, data, PARITY, assets, briefs, or existing reports; write only `docs/reports/2026-12-22-rune-upgrade-audit.md`.
- No commits, pushes, tags, PRs.
- `rg` never `grep`/`find`; `read` for files; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find` (use `dust` for sizes).
- Scope `rg`/`fd` to explicit paths; never scan `/` or `~` broadly. Never run cargo build/update inside this repo; read-only static analysis only.
- No GUI launch/probe; no gate/test/build/background shell.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
