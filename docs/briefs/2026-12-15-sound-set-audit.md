# 2026-12-15 — the sound set: are the 109 names on the right 24 groups?

## Why

`PARITY.md` row 80 records the audio sound set as differing: our port synthesises "24 synth groups with 4 takes for
109 named mp3s" the reference ships. The mp3s cannot be shipped, so a synthesiser stands in for each name — but the
**mapping** from a reference name to a synth group is data, and data can be wrong: an explosion voiced by a coin
preset, a giant's step voiced by a footstep, two names collapsed that the reference keeps distinct, a name routed to
a group whose envelope contradicts its use. The mixer audit (row 79) compared the mixer arithmetic, not the mapping.

## What to establish

1. **The reference's voice table.** Read the arm table `l(id, gain, rate, delay)` at `c3:7452-7698` and the named
   bank: every name, its id, its group/family if the bundle groups them, and any gain/rate/delay the arm gives it.
2. **Our mapping.** Read `audio/catalog.rs`, `audio/presets.rs`, `audio/names.rs`: every name → `Preset`, its gain,
   rate and delay, and which names are collapsed onto one preset.
3. **The comparison.** For each name (or each family where the bundle's names are many): is our preset the right
   *kind* — a roar as a roar, a step as a step, a trigger click as a click? Flag any name whose preset contradicts its
   use (envelope too short/long, rate wrong by more than a few percent), any bundle name we map to the wrong family,
   and any name we collapse that the bundle keeps distinct in a way a listener would hear.
4. **Verdict.** A ranked list of mismatches worth fixing (name, bundle family, our preset, why it is wrong, the
   smallest fix), and a list of what is correctly approximated with the reason (e.g. the mp3's exact timbre cannot be
   reproduced by the synth, only its family and envelope).

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a gate is running.
- Do not edit `PARITY.md`; propose row 80's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-sound-set-audit.md`: the reference's table with lines, our mapping, the per-name/family
verdicts, and the ranked fixes or the reasons the approximation stands.
