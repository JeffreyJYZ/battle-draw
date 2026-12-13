# 2026-12-13 — can a failed audio device be shown for real?

## Why

The device-error surface landed (`e17a4c6`) with tests and no capture, and the lane's own
report says why: nothing in the app can force a device failure, so a capture scene would
have to invent one. That honest gap has a cost — the one thing nobody has looked at is the
state a player actually sees when their speakers are broken, which is exactly the defect
that survived for months because a broken device looked like a mute.

This lane answers one question and writes one report. **It does not edit any source file.**

## The question

What is the smallest real mechanism that makes `audio::device::open` fail on this machine,
and can a `--snap` scene drive it without faking the state?

Things worth checking, in order:

- `src/audio/device.rs::open` calls `cpal::default_host().default_output_device()`. On macOS
  the host is CoreAudio; cpal exposes `HostTrait::output_devices`, `DeviceTrait::name`, and
  per-host options. Is there a documented way to enumerate and pick a device by name, so a
  scene can ask for one that is absent and get the real `Err("no output device named …")`?
- Is there an environment variable the platform honours that removes the default output
  device for a child process (`CPAL_HOST`, a CoreAudio device blacklist, a sandbox)? A
  mechanism that only works in CI is not useful for a capture on this machine.
- Does the null backend (`--no-audio`, `Config::null()`, the `null-audio` feature) go through
  `open()` at all, or does it skip the device entirely? If a null backend can be built with
  a *broken* device stub that returns `Err`, say what that would take and whether the error
  string would still be a real one.
- If a device-name selector is the answer, say exactly what it would cost: which functions
  take a name, what the user-visible behaviour would be (a `--device` flag? a prefs field?),
  and whether it changes what a normal launch does. A capture-only hack that a player could
  never reach is worth knowing about, but must be labelled as such.

## Deliverable

`docs/reports/2026-12-13-audio-error-capture.md`:

1. The mechanisms you tried, the exact command, and its output — including the observed
   failure string if one reproduces.
2. A recommendation: the smallest change that yields a genuine failure on this machine, or a
   statement that none exists and why.
3. If you recommend a source change, the files it would touch and the scene that would then
   exist, precise enough that another lane can implement it without the investigation.

## Rules

- **Read-only.** No edits, no commits, no builds that write to the tree beyond `target/`.
- You may run `target/release/battle-draw` with `RUNE_OPEN_INACTIVE=1` only. Never a plain
  launch, never a GUI that takes focus.
- The reference for "is this honest" is the production path: an `Err` produced by the same
  function a player's launch calls. A struct field set by hand in a scene is not a capture of
  the defect, and should be called out as such.
- Do not touch `PARITY.md`, the chart files, or another lane's report.
