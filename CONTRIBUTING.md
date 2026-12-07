# Contributing

Keep it small and boring.

## Before you push

Run the local gate:

```sh
./scripts/gate.sh
```

It runs exactly what CI runs: `cargo fmt --check`, `cargo clippy`,
`cargo test`, `cargo build --release`.

## Rules

- Format with `cargo fmt`. Do not hand-format.
- Clippy must pass (`cargo clippy`). `-D warnings` is not enforced yet
  because of pre-existing lints in `src/sim`; do not add new warnings.
- Tests must pass (`cargo test`).
- One tree, one target dir. Do not create a second `target-*` directory
  or a worktree per lane.
- Commit style: Conventional Commits (`feat:`, `fix:`, `docs:`, ...).
- No new dependencies without a stated reason in the PR.
- Do not edit `src/sim` or `Cargo.toml` from a packaging/docs change.