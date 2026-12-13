# 2026-12-13 — a device the audio engine can genuinely fail to open

## API added

- `audio::device::open(mixer, device_name: Option<&str>)` now resolves a named output
  device when `Some`, enumerating `cpal::default_host().output_devices()` and matching
  `DeviceDescription::name()` (falling back to `Device::to_string()`). `None` keeps the
  previous `default_output_device()` path, so a normal launch is unchanged.
  An unknown name returns `Err("no output device named \"<name>\"")`.

- `Engine::new_muted_device(enabled, muted, device_name: Option<&str>)` threads the name
  through to `device::open`. `new_muted` and `from_args_muted` delegate to it with `None`.

- `demo::scene_audio_error` (registered as the `audio-error` scene) rebuilds the engine
  against `"__none__"`, a name no machine has, so `open()` produces the real `Err`.
  Capture-only: never a user path.

## Exact sentence an unknown device produces

`no output device named "__none__"` (printed as `audio: no output device named "__none__"`).

## Capture path

- `docs/research/captures/2026-12-13/audio-error.png`

## Test pinning default-device behaviour

- `audio::tests::engine::a_normal_launch_asks_for_the_default_device`: `from_args_muted`
  delegates to the default-device path (`None`) and matches `new_muted(true, false)` on
  every observable field.

## Gate

- GATE_EXIT=0
- test result: ok. 1223 passed; 0 failed; 17 ignored
- test result: ok. 1262 passed; 0 failed; 17 ignored