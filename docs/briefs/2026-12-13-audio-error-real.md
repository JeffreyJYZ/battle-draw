# 2026-12-13 — a device the audio engine can genuinely fail to open

## Why

`docs/reports/2026-12-13-audio-error-capture.md` established that no capture of the
broken-device state can be taken today: `--snap` builds `Engine::new_muted(false, …)`, which
never calls `audio::device::open`, and cpal has no environment override to remove the default
output device. So the one screen a player sees when their speakers are broken has never been
looked at — which is exactly how a broken device looked like a mute for months.

The point of this lane is to make that failure real rather than painted: the string on screen
must come from `open()` failing, not from a scene setting a field.

## What to do

1. Give the audio engine a way to ask for a named output device:
   `audio::device::open` should resolve a device from an optional name (default when `None`),
   returning the same kind of sentence it returns today when the default device is missing —
   e.g. `no output device named "<name>"` for an unknown name. `DeviceTrait::name` plus
   `HostTrait::output_devices` is what cpal exposes; read the docs before writing it, and keep
   the existing rate/format negotiation untouched.
2. Thread it through the engine: a constructor that takes `Option<&str>` (or an equivalent),
   with the current constructors delegating to it unchanged, so a normal launch behaves
   exactly as it does now.
3. A capture-only entry point for the state, exercised only when `--snap` is used: the
   `--snap-state=audio-error` scene builds the engine against a name no machine has, so the
   `Err` is produced by the same function a player's launch calls.
4. Capture it: `RUNE_OPEN_INACTIVE=1 target/release/battle-draw --snap
   docs/research/captures/2026-12-13/audio-error.png --settle --snap-state=audio-error --no-audio`
   and the same on the battle screen if the surface exists there. Report the paths.

## Constraints

- The player-facing launch must be byte-identical in behaviour: same default device, same
  error sentences, same `audio_error()` surface. A test should pin that a normal launch still
  asks for the default device.
- `muted` and `broken` must remain visibly different states; do not collapse them.
- Do not add a user-facing device picker. This is a capture path, and any comment that
  mentions it must say so.
- Files: `src/audio.rs`, `src/audio/device.rs`, `src/audio/tests.rs` (or a sibling test
  module), `src/demo.rs`, `src/main.rs` if the flag needs registering, `src/prefs.rs` or
  `src/app.rs` only if the constructor change forces it. Nothing else — in particular not
  `src/ui/**`, `PARITY.md` or any existing report.
- 200-line cap per file, tests included; put new tests in their own module rather than
  growing a file past it.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-audioerr2-gate.log 2>&1`. Report `GATE_EXIT` and both `test result:` lines. Never
  pipe a test or gate run, and never wait on a background run with `sleep`.
- Do not commit or push.

## Report

Write `docs/reports/2026-12-13-audio-error-real.md`: the API you added, the exact sentence an
unknown device produces, the capture paths, the test that pins the default-device behaviour,
and anything that proved impossible.
