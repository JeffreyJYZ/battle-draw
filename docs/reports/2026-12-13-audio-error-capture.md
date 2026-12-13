# 2026-12-13 — can a failed audio device be shown for real?

## Question

What is the smallest real mechanism that makes `audio::device::open` fail on this machine, and can a `--snap` scene drive it without faking the state?

## Mechanisms tried

1. `--no-audio` (skips `open` entirely).
   - `Engine::from_args_muted` → `new_muted(!args.contains("--no-audio"), …)`; with the flag, `enabled=false` and `audio_error=None`.
   - Command: `RUNE_OPEN_INACTIVE=1 ./target/release/battle-draw --snap /tmp/x.png --snap-state=paused --no-audio`
   - Result: no "audio:" line, and the state has no `audio_error`. Not a capture of the defect; it is the off path.

2. cpal environment / host selection.
   - Read `~/.cargo/registry/src/…/cpal-0.18.2/src/platform/mod.rs`: `default_host()` on macOS is `CoreAudioHost::new().expect(…)`, with no env-var branch. Searched the crate for `env::var`/`getenv`: only `CI` (test skip) and `PIPEWIRE_RUNTIME_DIR`/`XDG_RUNTIME_DIR` (Linux). No `CPAL_HOST` or device blacklist on macOS.
   - Conclusion: no environment variable removes or renames the default output device for a child process.

3. Sandbox denying CoreAudio.
   - Profile `/tmp/sb.sb`: `(version 1)(allow default)(deny mach-lookup (global-name "com.apple.audio.coreaudiod"))`.
   - Command: `RUNE_OPEN_INACTIVE=1 sandbox-exec -f /tmp/sb.sb ./target/release/battle-draw --demo-window >/tmp/sb.log 2>&1` (killed after 5 s).
   - `/tmp/sb.log`: empty. The sandbox either blocked window startup before `open()` ran, or the process never reached audio; no "audio: …" line was produced. Not a usable capture mechanism.

4. System state.
   - `system_profiler SPAudioDataType`: one output device, "MacBook Air Speakers", marked both Default Output and Default System Output. No null/secondary device exists to select.
   - There is no `SwitchAudioSource`/`audiodevice` utility on PATH, so the default cannot be moved to a broken device from a script.

5. What `open()` actually needs to fail.
   - `src/audio/device.rs:17-20`: `cpal::default_host().default_output_device().ok_or_else(|| "no default output device")`. Failure requires `default_output_device()` to return `None`, i.e. CoreAudio reporting no default output device. On this machine that never happens while the built-in speakers exist.

6. The `--snap` path is headless by construction.
   - `src/prefs.rs:123-128`: `AppState::headless()` → `launch(MutePref::memory(), true)` → `Engine::new_muted(false, …)` (device off, `audio_error=None`).
   - `src/demo.rs:354-457`: every `SnapState` starts from `AppState::headless()` (or `demo_state`, which is headless). So `--snap` never calls `device::open` at all; the device-error branch in `ui/topbar.rs` is exercised only by `a_failed_device_marks_the_sound_button_and_shows_its_reason`, which sets `audio_error` by hand.

## Result

No mechanism on this machine makes `audio::device::open` return `Err` during a `--snap` run, and none of the tried mechanisms produces the real string. The `--snap` path is headless by design, so it never touches the device; and the one non-headless path (`AppState::new`) succeeds here because the built-in speakers are the default output.

## Recommendation

There is no honest `--snap` capture of the broken-device state on this machine today. A scene that sets `audio_error = Some("no default output device")` by hand (as the existing test does) is **not** a capture of the defect and must be labelled as a synthetic representation, not a measured state.

If a real capture is wanted, the smallest change is a device selector, not a fake:

- Touch `src/audio/device.rs::open` (and `Engine::new_muted`/`from_args_muted` in `src/audio.rs`) to accept an optional device name: enumerate `cpal::default_host().output_devices()`, pick the one whose `DeviceTrait::name()` matches, else `None` → `Err("no output device named {name}")`. The default (no name) keeps today's `default_output_device()` behaviour, so a normal launch is unchanged.
- Add a `--audio-device <name>` flag (or `BATTLE_DRAW_AUDIO_DEVICE`) feeding that parameter, documented as debug-only.
- For a capture, launch with `--audio-device=__none__` (a name that cannot match) under `RUNE_OPEN_INACTIVE=1`; `open` then returns the real `Err` from the same function a player's launch calls. The capture must be a window capture of that running (non-headless) instance, not a `--snap` frame, because `--snap` is headless and never calls `open`.

Cost: ~20 lines in `device.rs`, a parameter through `Engine`, and the flag plumbing in `main.rs`/`demo.rs`. It adds no behaviour to a normal launch (default name = `None` → current path) and keeps the existing error string shape so `ui/topbar.rs` needs no change. Even then, the resulting capture is of a debug-only trigger, not a state a player can reach, and should be labelled as such in `PARITY.md`/docs.

## Verdict

None exists today. The by-hand scene is the only available representation of the broken-device state and is not a measurement of it. Any future capture should be produced by the device-selector change above and explicitly labelled as a debug-triggered capture.