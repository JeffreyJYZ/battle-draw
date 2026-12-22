# `src/sim/mod.rs` back to the 200-line cap

2026-12-23 · addendum to `docs/reports/2026-12-23-cavalry-melee-x.md` ·
branch `fix/cavalry-engage-exact`

`src/sim/mod.rs` was 201 lines, one over the changed-file cap. The redundant
attribute removed is:

```rust
#[cfg(test)]
#[path = "bullet_near_miss_tests.rs"]
mod bullet_near_miss_tests;
```

which became:

```rust
#[cfg(test)]
mod bullet_near_miss_tests;
```

The `#[path]` was redundant because the file name already matches the module
name, so Rust resolves `src/sim/bullet_near_miss_tests.rs` by itself. No module
moved or was reordered, and nothing else changed.

## Verification

- `wc -l src/sim/mod.rs` → `200`
- `cargo fmt --check`: clean
- `cargo clippy --all-targets`: no warnings
- `cargo test --lib cavalry`: 39 passed, 0 failed (includes
  `sim::bullet_near_miss_tests::ape_and_cavalry_lose_their_exact_suppression`)

## Changed files

- `src/sim/mod.rs` (one attribute line removed)
- `docs/reports/2026-12-23-cavalry-mod-cap.md` (this report)

No commits or pushes; the full gate is left to the coordinator.
