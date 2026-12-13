//! Alive counts per brush from a snapshot: the merged rows and the per-team split.

use crate::sim::snapshot::Snapshot;

/// Alive units per brush, in first-appearance order in the snapshot's unit list — the order the
/// units entered the drawing — never by count. Sorting by count swapped two rows mid-battle
/// whenever their numbers crossed, so a player tracking one brush ended up reading the other's
/// line. Rank comes from each brush's first unit in the list whether that unit lives or not
/// (dead units stay in the list), so a brush whose earliest unit dies keeps its place; brush id
/// breaks any tie, which makes the order total and deterministic for a given snapshot.
pub fn counts(snap: &Snapshot) -> Vec<(u32, u32)> {
    let mut per: Vec<(u32, u32, usize)> = Vec::new();
    for (at, u) in snap.units.iter().enumerate() {
        let id = u.brush.0;
        match per.iter_mut().find(|(b, _, _)| *b == id) {
            Some((_, n, _)) => {
                if u.alive {
                    *n += 1;
                }
            }
            None => per.push((id, u32::from(u.alive), at)),
        }
    }
    per.retain(|(_, n, _)| *n > 0);
    per.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0)));
    per.into_iter().map(|(brush, n, _)| (brush, n)).collect()
}
/// Alive units per brush split by team, as `(brush, red, blue)` in the same
/// first-appearance order [`counts`] establishes. A brush lists once with both
/// numbers, so a side wiped out still shows its zero beside every brush the
/// other side fielded instead of its column vanishing mid-battle.
pub fn team_counts(snap: &Snapshot) -> Vec<(u32, u32, u32)> {
    let mut per: Vec<(u32, u32, u32, usize)> = Vec::new();
    for (at, u) in snap.units.iter().enumerate() {
        let id = u.brush.0;
        let side = match u.team {
            1 => 2,
            0 => 1,
            _ => continue,
        };
        match per.iter_mut().find(|(b, _, _, _)| *b == id) {
            Some((_, red, blue, _)) => {
                if u.alive {
                    if side == 1 {
                        *red += 1;
                    } else {
                        *blue += 1;
                    }
                }
            }
            None => {
                let (red, blue) = match (side, u.alive) {
                    (1, true) => (1, 0),
                    (2, true) => (0, 1),
                    _ => (0, 0),
                };
                per.push((id, red, blue, at));
            }
        }
    }
    per.retain(|(_, red, blue, _)| *red + *blue > 0);
    per.sort_by(|a, b| a.3.cmp(&b.3).then(a.0.cmp(&b.0)));
    per.into_iter()
        .map(|(brush, red, blue, _)| (brush, red, blue))
        .collect()
}

#[cfg(test)]
#[path = "counts_tests.rs"]
mod tests;
