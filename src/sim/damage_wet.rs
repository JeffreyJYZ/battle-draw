//! The water-armour predicate, split from `damage.rs` with the helpers it
//! reads so both files stay under the repo's line cap.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::defs_table::swims_for;
use crate::sim::terrain_hazards::WET_DEPTH;
use crate::sim::world::World;

/// Extracted `t.water.wetAt(units, e)` (`c3e6031.pretty.js:12250-12256`):
/// no grid, `z > 0`, a climb or insufficient depth all read dry; an aquatic
/// body reads `depthUnder` (water beneath live ice), everyone else `depthAt`.
/// The depth helpers belong to [`World`], so no math is repeated here.
pub fn wet(w: &World, i: usize) -> bool {
    let u = &w.units[i];
    if u.z > 0.0 || u.stance.climb > 0.0 {
        return false;
    }
    let depth = if swims_for(&UNIT_DEFS[u.def].name) {
        w.depth_under(u.pos)
    } else {
        w.depth_at(u.pos)
    };
    depth >= WET_DEPTH
}
