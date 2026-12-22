# Addendum: `src/sim/mod.rs` back under the line cap

Follow-up to `docs/reports/2026-12-23-roman-marching.md`. Registering
`roman_march` took `src/sim/mod.rs` to 201 lines, one over the 200 line cap
for changed files.

## Change

No module moved or reordered. One redundant path attribute was removed from
the existing Roman shield block test registration, whose file name already
equals its module name:

```rust
#[cfg(test)]
#[path = "roman_shield_block_tests.rs"]
mod roman_shield_block_tests;
```

became

```rust
#[cfg(test)]
mod roman_shield_block_tests;
```

`#[cfg(test)]` is kept, and the file is still found at its default path
`src/sim/roman_shield_block_tests.rs`.

## Exact size

```
200 src/sim/mod.rs
```

## Checks

- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: finished with no warnings.
- `cargo test --lib roman_march`: 9 passed, 0 failed, 1872 filtered out.

No other changes. Full gate is left to the coordinator.
