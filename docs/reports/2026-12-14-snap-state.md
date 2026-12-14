# 2026-12-14 — unknown --snap-state now fails loudly

Where the name was silently dropped: in src/main.rs the `--snap-state=NAME` block only translated the value when `SnapState::from_str(name).is_some()`; on any other value (including `kitfield`) it fell through and ran the app, rendering the default editor and exiting 0, so the capture looked valid.

What the refusal is: `SnapState::parse_result` (backed by the single `SNAP_STATE_TABLE`) returns an error naming the bad value and listing every valid name; main.rs prints it and exits 1 before any window opens. Empty, differently-cased and differently-punctuated values are refused (no fuzzy matching).

Real command: `target/debug/battle-draw --snap <tmp> --snap-state=kitfield` printed `battle-draw: unknown --snap-state value "kitfield"; valid states: ...` and exited 1; no PNG was written.

Valid-name test: `every_valid_snap_state_name_parses` asserts each table entry parses and `parse_result` accepts it; `refused_snap_state_names` asserts `kitfield`, `""` and `KitField` are refused with the bad value named.

A valid capture still works: `--snap-state=kit-field` wrote a 2560x1440 PNG.

A silent default is worse than a crash in a capture harness because a plausible but wrong picture manufactures false evidence; a refusal stops the pipeline at the input.