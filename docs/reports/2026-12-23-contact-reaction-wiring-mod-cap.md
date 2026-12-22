# mod.rs line-cap addendum

Addendum to `docs/reports/2026-12-23-contact-reaction-wiring.md`.

`src/sim/mod.rs` was 201 lines, one over the 200-line cap for a changed file.
No module was moved or reordered. One redundant attribute was removed:

```diff
 #[cfg(test)]
-#[path = "grenade_bounce_sound_tests.rs"]
 mod grenade_bounce_sound_tests;
```

The filename already matches the module name, so `#[path]` changed nothing;
`#[cfg(test)]` stays.

`wc -l src/sim/mod.rs` now prints:

```
200 src/sim/mod.rs
```

Verification, raw output:

- `cargo fmt --check`: clean, no output.
- `cargo clippy --all-targets`: `Finished` with zero warnings.
- `cargo test --lib contact_reaction`: 10 passed, 0 failed, 1964 filtered
  out.

No other changes.
