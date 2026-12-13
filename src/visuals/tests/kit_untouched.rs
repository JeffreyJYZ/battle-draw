//! The collateral proof: regenerating `unit-geometry.json` is where unintended changes hide,
//! so the 23 brushes the kit lane did not touch must paint byte-identical loops to before.
//! The hashes are FNV-1a over the f32 bits of the rest entry loops (the painted silhouette),
//! the rest layer loops (tags included) and each pose's entry loops, recorded from
//! `7ec4d6d:assets/data/unit-geometry.json` before regeneration and independently
//! recomputed from that commit's file to confirm the table.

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

/// The 23 brushes the kit lane did not touch, hashed from `7ec4d6d`'s geometry file:
/// Soldier, Flamethrower, Sniper, Roman, Archer, Boar, Rat, Ant, Ape, Alligator, Piranha,
/// Snake, Cheetah, Slime, Giant, Dragon, Wall, Water, Ice, Mines, Banana Peel, Barrel, Tree.
const UNTOUCHED: &[(&str, u32)] = &[
    ("Soldier", 0x44729c0a),
    ("Flamethrower", 0x974c23f0),
    ("Sniper", 0xffd72e9b),
    ("Roman", 0x46162a47),
    ("Archer", 0xff60ba1c),
    ("Boar", 0x69c2d7eb),
    ("Rat", 0xe0b2cbf5),
    ("Ant", 0x4c6f8044),
    ("Ape", 0x9d6ddea6),
    ("Alligator", 0xbc468b51),
    ("Piranha", 0x4f7743b7),
    ("Snake", 0x1f6aed28),
    ("Cheetah", 0x8d058694),
    ("Slime", 0xbd37b039),
    ("Giant", 0x0a3eafc5),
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
