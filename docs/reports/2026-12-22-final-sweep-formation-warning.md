# Formation wheel addendum: clippy `nonminimal_bool` with exact NaN semantics

Branch `fix/final-sweep-formation`. Follow-up to
`docs/reports/2026-12-22-final-sweep-formation-contact.md`. One tree, no
worktree, no commit or push; the full gate is the coordinator's.

## The warning

`src/sim/formation_wheel.rs:95` carried the bundle's condition verbatim:

```rust
if pressured && !(mag >= 0.35 * total) {
```

Clippy flags the negated comparison as `nonminimal_bool`. The obvious rewrite
`mag < 0.35 * total` is **not** equivalent: when either side is NaN,
`!(a >= b)` is `true` while `a < b` is `false`. The bundle
(`c3e6031.pretty.js:5937`) evaluates the negated form in JavaScript, where a
NaN comparison is also false and then negated to true, so the rewrite would
change behaviour for a NaN pressure total.

## The fix

```rust
let weak = mag.partial_cmp(&(0.35 * total));
if pressured && matches!(weak, None | Some(std::cmp::Ordering::Less)) {
```

`partial_cmp` returns `None` for any NaN operand, `Less` below, `Equal` at the
threshold and `Greater` above, which reproduces `!(mag >= threshold)` exactly:

| `mag` vs threshold | `!(mag >= th)` | `matches!(.., None \| Less)` |
| --- | --- | --- |
| less | true | true |
| equal | false | false |
| greater | false | false |
| either NaN | true | true |

`pressured = mag > 0.6` is already false for a NaN magnitude, so the pin that
matters is a NaN `total` with a finite magnitude: the bundle clears
`wheeling`, and the `mag < total` rewrite would instead enter the wheel branch.
No `#[allow]` was needed and no other line changed.

## Verification (foreground, raw output to files)

- `cargo clippy --all-targets`: exit 0, no warning or error lines.
- `cargo test --lib formation`: `ok. 27 passed; 0 failed; 0 ignored`.
- `cargo fmt --check`: clean.

## File size (`wc -l`)

| file | lines |
| --- | --- |
| `src/sim/formation_wheel.rs` | 115 |

Under 200.

## Changed files

- `src/sim/formation_wheel.rs`
- `docs/reports/2026-12-22-final-sweep-formation-warning.md` (this addendum,
  new)

No other file changed. Full gate not run.
