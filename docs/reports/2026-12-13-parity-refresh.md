# Parity refresh report

Old base: `0af4f1fe`. New base: `4fbd01c` (origin/main after fetch).

Rows re-read against changed files: 51 cited files changed; the rows that cite them
(rows 4,5,8,9,10,12,13,16,17,18,19,20,21,24,25,26,28,31,33,35,37,51,52,53,56,58,59,60,61,62,63,65,73,74,75,76,77,80,80a,80b,80c,85,86,88,90,91,95,96,97,98,100,101,102,103,104,105,106) were re-read.

Corrected rows:
- 80c (audio device): old text claimed a fixed 48 kHz / f32 stream that refused and played mute.
  Current code resamples to the device rate and converts sample formats, reporting failure.
  Delta rewritten; status stays differs (platform concern, no reference counterpart).

New rows:
- 107: result team row counts pushed to the right edge (match). CSS `.report-unit-counts{margin-left:auto}`.
- 108: result team row draws the unit's icon before the name (match). 28x22 slot, empty on Total row.

New counts: 111 rows. match 90, differs 18, missing 1, invented 2.

Rows that could not be judged without running: none added; the "Could not judge" section
remains as written (captures pending).