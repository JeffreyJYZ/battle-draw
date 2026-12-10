# Brief: audit the palette and brush changes

## Why

`PARITY.md` on `main` scores 101 rows and stops before the palette and brush work: the wordmark removal, the movable character panel, and the wheel-resize law with its ring range, default and wall factor. This pass scores those, without rewriting the rows that still describe the same code.

## Goal

Read-only rewrite of `PARITY.md` at the current `origin/main`. Record the SHA and how it was verified (`git fetch origin main`, `git rev-parse origin/main`).

- Re-score the existing rows only where the code changed; carry a citation forward only when the code is byte-identical.
- Add or update rows for:
  - the character panel being movable, with chips hitting at the moved rectangle and the panel clamped inside the window, recorded as an addition with no reference counterpart, since the reference's toolbar is fixed;
  - the wordmark removed, recorded the same way, as an intentional difference from the page it was copied from;
  - the wheel resize law: `size * exp(0.0015 * -delta)`, the ring clamped 8 to 320 px, and the default at 28, against `c3:9471-9477`, `:9704-9712`, `:9432`;
  - the wall brush painting at 0.75 of the size in both stroke and ring, against `c3:9427`, `:9539`, `:9704-9705`.
- Bucket every non-match as accepted divergence, accepted by the feature-complete rule, or open, and keep the vocabulary and table shape.
- State the counts at the top and print the open list explicitly, even when empty.

## Evidence standard

A row is `match` only where the code does what the bundle does, cited on both sides. A test existing is not evidence; its assertion is. Where a behaviour was proven by a capture or a bench, cite the code that produced the number.

## Files

`PARITY.md` only.

## Rules

`rg` never `grep`/`find`. No build, no run, no GUI. Work from a fresh clone or a clean checkout of `origin/main`, never a feature branch whose base is older than the rows being described.