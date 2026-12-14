# 2026-12-14 — the capture CLI must refuse a flag where it wants a value

## Why

Two capture artefacts this session came from the same hole in argument handling rather than from a lane's
carelessness:

- `--snap --size 1024x640` wrote a **53 KB JSON dump named `--size`** into the repository root, because `--snap`
  took the next token as its output path without noticing it was another flag;
- `--snap-state kit-field` as two shell tokens is **silently ignored**: only `--snap-state=NAME` (and the quoted
  single-token `--snap-state NAME`) reach the parser, so the two-token form renders the default editor with exit
  0 and a PNG identical to the bogus-name capture (`shasum` equal, measured 2026-12-14). The value is not
  strayed into the child; the flag is never seen at all.

Neither is hypothetical: both happened, and both produce a file or a run that looks valid. A capture harness is
the one place where a plausible but wrong result is worst, so its parser should refuse rather than invent a path.

## What to establish and fix

1. Read how `--snap`, `--size`, `--settle` and `--snap-state` are parsed (`src/main.rs`), and list every place a
   value is taken from the following token.
2. A value that begins with `-` (a flag, or `--`) must be **refused with a non-zero exit and a message naming the
   flag and the token**: `--snap --size 1024x640` must not write anything. If a legitimately dash-leading path is
   a real use case, say so and require `--snap=<path>` for it rather than weakening the refusal.
3. The two-token `--snap-state NAME` form must work or be refused by name — never silently ignored. `--snap-state=NAME`,
   `--snap-state NAME` as one quoted token, and `--snap-state NAME` as two tokens must all behave identically and
   apply the scene, or every unsupported form must exit non-zero with a message. Prefer implementing the two-token
   form, since it is what a shell user types; `--snap-state` with no value at all is refused.
4. Unknown `--` flags are worth one line of thought: if the parser silently ignores them today, say so in the
   report rather than changing it in this lane.

## Proof

- Tests for the refusals and for both snap-state forms (the parser or the decision function, no window).
- The real commands: `--snap --size 1024x640` exits non-zero, prints the message, and no file named `--size`
  appears; the three `--snap-state` forms produce **byte-identical** captures (same `shasum`) that show units and
  the PAUSED badge, or each unsupported form is refused with a message and a non-zero exit. Quote exit statuses,
  hashes and filenames.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-cli-values-gate.log`; report `GATE_EXIT` and every
  `test result:` line.

## Rules

- Files you own: `src/main.rs`, the argument-parsing helper if you extract one, and its test module. Do **not**
  touch `src/demo.rs`, `tools/geom/**`, `PARITY.md`, `src/ui/**`.
- `cargo fmt` then `cargo fmt --check`.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-cli-values.md`: the parser map, what was refused, both snap-state forms proven, and one
sentence on why a flag-as-path is a false-evidence generator rather than a convenience.
