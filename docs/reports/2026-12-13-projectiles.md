# Projectiles: streaks, not stray pixels

## Shapes per kind

- Rifle round (no blast, no plasma, no tracer): thin dash 12x2, orange.
- Sniper tracer (trail > 0): 14-30 x 2.5, orange.
- Plasma bolt (plasma): 18x6 rounded lump, purple.
- Grenade/blast (blast > 0): 16x10 rounded lump, purple.
- Zero-velocity: circle fallback radius 3+.

Each is a filled polygon streak along `vel`, with a rounded tip at the head. No squares.

## Tests

- `battle::field::projectile_tests::a_right_moving_projectile_is_longer_along_than_across`
- `...::a_down_moving_projectile_is_longer_along_than_across`
- `...::a_grenade_class_projectile_is_larger_than_a_rifle_round`

Measured from painted shape (extent of ops), not intended rect.

## Capture

- `docs/research/captures/2026-12-13/projectile-streak.png` (running-battle, 1280x720)
- Binary mtime Dec 13 15:30, source mtime 15:27.

## Could not judge from still

- Whether streaks read as shots at speed; need live volley motion. Single frame shows direction and size difference.