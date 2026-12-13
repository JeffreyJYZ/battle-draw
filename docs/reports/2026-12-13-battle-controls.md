# Battle controls — 2026-12-13

## Placement

- Back control: `back` key, left of the four strip icons (x = first icon x - 44 - 8, y aligned to icon strip), so the strip's count and flush-right geometry are untouched.
- Step control: `step` key, beside the paused pill (right of it), drawn only when paused.

## Behaviour

- Back calls `AppState::back_to_editor`, the same path Escape uses.
- Step calls `run::step_once`, the same path the `.` key uses, advancing one tick.

## Tests

- `back_exists_on_running_and_held`
- `step_exists_only_while_paused`
- `back_dispatches_escape_path`
- `step_dispatches_one_tick`
- `back_press_does_not_reach_canvas`
- `step_press_does_not_reach_canvas`

## Captures

- `docs/research/captures/2026-12-13/running-battle.png`
- `docs/research/captures/2026-12-13/paused.png`
EOF