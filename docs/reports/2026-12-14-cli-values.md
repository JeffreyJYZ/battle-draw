# 2026-12-14 — capture CLI refuses a flag where it wants a value

## Parser map

`src/main.rs::normalize_args` now runs before `demo::Launch::parse` and before Rune sees the args. It walks the
argv once and owns every place a value is taken from the following token:

- `--snap <path>` (Rune's flag, value required): validate the next token is present and does not start with `-`;
  otherwise refuse. Valid pairs pass through unchanged.
- `--snap-state <name>` (two tokens): fold into `--snap-state=<name>`. Missing or flag-looking value refused.
- `--snap-state=<name>`: pass through; empty value refused.
- everything else: pass through.

`--size`, `--settle`, `--scene` and the rest are Rune's own flags and are not re-validated here.

## Refusals

- `--snap --size 1024x640` exits 1, prints `battle-draw: --snap expected an output path, got flag `--size``, and
  writes no file named `--size` (verified: file absent).
- `--snap-state` with no value exits 1: `battle-draw: --snap-state requires a state name`.
- `--snap-state <flag>` exits 1 naming both `--snap-state` and the token.

## Snap-state forms

All three spellings now produce byte-identical captures:

- `--snap-state=kit-field` → sha256 `09d7b64d6b158799930d056e012cbb7146b7cb92`
- `'--snap-state kit-field'` (one quoted token) → same hash
- `--snap-state kit-field` (two tokens) → same hash

All three exit 0 and show the kit-field scene (units and the PAUSED badge).

## Why a flag-as-path is a false-evidence generator

A flag taken as a filename produces a file that looks like a successful capture (correct size, valid exit code) while
containing none of the intended render, which is worse than a crash because it gets quoted as evidence.