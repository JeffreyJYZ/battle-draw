# Clean every compiler and clippy warning repo-wide

On branch `fix/warning-cleanup`, cut from current main content after the animation and jitter-polish fixes. One tree, no worktree. The repo currently builds with 12 clippy warnings in the lib, 1 in the bin and 10 test-compile warnings; the project rule treats warnings as defects. Fix all of them without changing behavior, and leave zero warnings.

## Required work

1. Run `cargo clippy --all-targets` and `cargo test --no-run` (foreground) to get the exact current warning list; do not trust stale line numbers in this brief.
2. Fix every warning across `src/` (lib, bin and tests) while preserving behavior exactly: unnecessary comparisons (`src/ui/palette/tooltip.rs:19`), clamp-like pattern (`src/battle/field.rs:78`), too many arguments (`src/battle/terrain_water_union.rs`, `src/visuals/dragon_warp.rs`), redundant closure / `?` rewrite / `from_str` trait confusion (`src/demo.rs`), collapsible ifs (`src/sim/ai.rs`, `src/sim/projectile_arrow.rs`, `src/ui/chip/terrain_geo.rs`), excessive float precision (`src/sim/peel_pool.rs`, verify same f32 bits), useless format (`src/ui/palette/tooltip.rs`), doc list indentation (`src/main.rs`), unused imports/mut/variables in test files (`chrome_controls_tests.rs`, `e2e_hover_tests.rs`, `flinch_tests.rs`, `peel_pool_tests.rs`, `arm_layer.rs`, `duck_eye.rs`, `terrain_ice_stroke_tests.rs`), plus any warning introduced by recent jitter changes. For `too_many_arguments` prefer a justified `#[allow]` with a one-clause reason or a minimal behavior-preserving parameter struct; do not silence a real lint broadly. For `from_str`, implement `std::str::FromStr` or use a justified allow; keep callers working.
3. Do not use `--write --unsafe`; do not reformat unrelated code; keep every changed/new file <=200 lines where possible and avoid unrelated module reorder. Do not touch `docs/reports/2026-12-14-hud-pass.md`, `crops/`, Cargo/vendor, existing reports/briefs.
4. Verify:
   - `cargo clippy --all-targets` -> zero warnings in every target (capture exact command output; check the summary lines).
   - `cargo test --no-run` -> zero warnings.
   - `cargo fmt --check` -> clean.
   - Foreground targeted tests for every touched module (use the test names/modules covering files changed; at least `cargo test --lib` if practical, but no full gate `scripts/gate.sh`).
   - Fail-on-old where behavior preservation is nontrivial (e.g. `from_str`, `?` rewrite): confirm equivalent behavior via existing/new focused tests and report.
5. Write new report `docs/reports/2026-12-22-warning-cleanup.md` with current warning list before, each fix by file/line, clippy/test-no-run outputs, fmt, targeted tests, exact `wc -l` for changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through head/tail/rg/any filter; print test output raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after checks and report; no extra verification loops.
