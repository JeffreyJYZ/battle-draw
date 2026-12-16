//! The collateral proof: regenerating `unit-geometry.json` is where unintended changes hide,
//! so these 23 brushes must paint byte-identical loops unless a change names them.
//! The table now pins each brush's silhouette as it stands after both the kit
//! transcription and the feet work (the prone Sniper boots and the standing leg
//! taper), so a later regeneration that moves one of them fails here.
//! The hashes are FNV-1a over the f32 bits of the rest entry loops (the painted silhouette),
//! the rest layer loops (tags included) and each pose's entry loops. Eighteen were recorded
//! from `7ec4d6d:assets/data/unit-geometry.json` before regeneration and independently
//! recomputed from that commit's file; the five the feet work moved were re-recorded
//! from the regenerated file on 2026-12-13 (see the table comment), as were the four the
//! rifle arm moved later that day. Giant was re-recorded 2026-12-16 (`0x0a3eafc5` -> `0xf3697d99`)
//! for the authored rest pupil moving to `[0.45, -2.3325]` with `+look*GIANT_HEAD`; its pupil layer
//! is the only loop that moved, and the other twenty-two brushes stay byte-identical controls.

use crate::visuals::tests::data::{Row, RowLayer, RowLoop, rows};

fn row(name: &str) -> Row {
    rows()
        .into_iter()
        .find(|r| r.name == name)
        .expect("brush row")
}

/// FNV-1a (32-bit) over a byte stream, the same stream the recorded hashes were taken over.
struct Fnv(u32);

impl Fnv {
    fn byte(&mut self, b: u8) {
        self.0 ^= u32::from(b);
        self.0 = self.0.wrapping_mul(0x0100_0193);
    }
    fn u32(&mut self, v: u32) {
        for i in 0..4 {
            self.byte((v >> (8 * i)) as u8);
        }
    }
    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }
    fn text(&mut self, s: &str) {
        for b in s.bytes() {
            self.byte(b);
        }
        self.byte(0);
    }
    fn loops(&mut self, loops: &[RowLoop]) {
        self.u32(loops.len() as u32);
        for l in loops {
            self.byte(u8::from(l.hole));
            self.u32(l.pts.len() as u32);
            for p in &l.pts {
                self.f32(p[0]);
                self.f32(p[1]);
            }
        }
    }
    fn layers(&mut self, layers: &[RowLayer]) {
        self.u32(layers.len() as u32);
        for l in layers {
            self.text(&l.tag);
            self.loops(&l.loops);
        }
    }
}

fn hash(row: &Row) -> u32 {
    let mut f = Fnv(0x811c_9dc5);
    f.loops(&row.loops);
    f.layers(&row.layers);
    for p in &row.poses {
        f.text(&p.name);
        f.loops(&p.loops);
    }
    f.0
}

/// The 23 brushes the kit lane did not touch, hashed from `7ec4d6d`'s geometry file, with
/// five re-recorded on 2026-12-13 for the feet work: Soldier, Flamethrower, Roman and
/// Archer moved only by the standing leg taper in their `foot.0`/`foot.1` layers (Roman's
/// `roman0` to `roman4` pose layers likewise); Sniper moved by that taper and by the prone
/// boots splitting into `foot.0`/`foot.1` pose layers. Four more were re-recorded on
/// 2026-12-13 for the holding arm folded into the body layer: Soldier, Sniper and Archer
/// (the arm protrudes past the body silhouette, so their entry loops move) and Roman (the
/// arm sits inside its entry union, so only its body layer loop moves). Giant was re-recorded on
/// 2026-12-16 from the regenerated file after its authored pupil moved; no assertion was relaxed.
/// The other eighteen are unchanged since `7ec4d6d` and stay as controls, at least one per category (animals and
/// mythical brushes, terrain and props). Soldier, Flamethrower, Sniper, Roman, Archer,
/// Boar, Rat, Ant, Ape, Alligator, Piranha, Snake, Cheetah, Slime, Giant, Dragon, Wall,
/// Water, Ice, Mines, Banana Peel, Barrel, Tree.
const UNTOUCHED: &[(&str, u32)] = &[
    ("Soldier", 0xfdb9f825),
    ("Flamethrower", 0x772eefff),
    ("Sniper", 0xa6697191),
    ("Roman", 0x738175c8),
    ("Archer", 0x9e934389),
    ("Boar", 0x69c2d7eb),
    ("Rat", 0xe0b2cbf5),
    ("Ant", 0x4c6f8044),
    ("Ape", 0x9d6ddea6),
    ("Alligator", 0xbc468b51),
    ("Piranha", 0x4f7743b7),
    ("Snake", 0x1f6aed28),
    ("Cheetah", 0x8d058694),
    ("Slime", 0xbd37b039),
    ("Giant", 0xf3697d99), // re-recorded 2026-12-16 for the authored pupil move, not relaxed
    ("Dragon", 0xf17b5dee),
    ("Wall", 0xd568932d),
    ("Water", 0x1622c2ec),
    ("Ice", 0x6f60b178),
    ("Mines", 0x5902f886),
    ("Banana Peel", 0x6b1941bf),
    ("Barrel", 0x35841166),
    ("Tree", 0xa7699d37),
];

#[test]
fn untouched_brushes_paint_byte_identical_silhouettes() {
    assert_eq!(UNTOUCHED.len(), 23, "the untouched set shrank");
    for &(name, want) in UNTOUCHED {
        let got = hash(&row(name));
        assert_eq!(
            got, want,
            "{name} painted loops changed under regeneration: {got:#010x}"
        );
    }
}
