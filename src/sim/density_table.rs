//! Per-unit penetration density, split from `defs_table.rs` so the loader stays
//! under the repo's per-file cap.
//!
//! The bundle declares `density` on the bodies it wants shots to spend more
//! penetration on: Giant 5 (`c3:21360`), Dragon 6 (`:1447`), Cavalry 2
//! (`:15615`), Alligator / Ape / Boar 1.5 (`:2108`, `:17249`, `:22476`),
//! Cheetah 1.2 (`:23122`), Piranha / Snake 0.6 (`:5192`, `:20785`), Rat /
//! Slime 0.3 (`:13837`, `:18711`), and props 99 (`:15051`, `:18109`,
//! `:23497`, `module527.txt:418`). The same numbers are now carried in
//! `unit-stats.json`; this map is the loader's fallback for a def that has no
//! key, and names the declarations the JSON cannot hold (Barrel, Tree, Frog,
//! hill). `density ?? 1` is the bundle default (`c3:6358`).

/// The body's density when its JSON row leaves the key absent.
pub fn density_for(name: &str) -> f32 {
    match name {
        "Giant" => 5.0,
        "Dragon" => 6.0,
        "Cavalry" | "Barrel" => 2.0,
        "Alligator" | "Ape" | "Boar" => 1.5,
        "Cheetah" => 1.2,
        "Piranha" | "Snake" => 0.6,
        "Rat" | "Slime" | "Frog" => 0.3,
        super::defs_table::HILL => 99.0,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundle_declaration_has_its_number() {
        assert_eq!(density_for("Giant"), 5.0);
        assert_eq!(density_for("Dragon"), 6.0);
        assert_eq!(density_for("Cavalry"), 2.0);
        assert_eq!(density_for("Boar"), 1.5);
        assert_eq!(density_for("Ape"), 1.5);
        assert_eq!(density_for("Alligator"), 1.5);
        assert_eq!(density_for("Cheetah"), 1.2);
        assert_eq!(density_for("Rat"), 0.3);
        assert_eq!(density_for("Slime"), 0.3);
        assert_eq!(density_for("Piranha"), 0.6);
        assert_eq!(density_for("Snake"), 0.6);
        assert_eq!(density_for(super::super::defs_table::HILL), 99.0);
        assert_eq!(density_for("Soldier"), 1.0);
    }
}
