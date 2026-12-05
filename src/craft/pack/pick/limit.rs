//! The words of the gates of a dig: a pick that digs no deeper, a stone too hard for it, the ground
//! of the base, which no dig opens, a block or level dig where none may be made, and a fill the pack
//! cannot pay. Each is a short first sentence, which the toast shows as its title on one line, then
//! what to do.

use bevy::math::DVec3;

use super::tier::{dig_depth_limit, tier_name};
use crate::home::Base;
use crate::ui::units::fixed;
use crate::universe::BodyId;

/// Metres past the footprint of the base where the ground still may not be dug: wider than the widest
/// dig, so no dig beside the base eats into its ground or the things that stand on it.
pub const BASE_MARGIN: f64 = 6.0;

/// What a dig on the ground of the base is told.
pub const BASE_WORDS: &str = "No digging at the base. Dig further out.";

/// What a block or level dig is told where the session opens no region.
pub const SHARED_WORDS: &str =
    "Freeform only here. Block and level digs do not work in a shared world yet.";

/// What a block or level dig is told when it would reach the seam between two faces of the planet.
pub const SEAM_WORDS: &str =
    "Freeform only here. Block and level digs stop near a seam of the planet.";

/// Returns what a level dig is told when its fill takes `units` of basalt and the pack holds `held`.
pub fn fill_refusal(units: u16, held: u32) -> String {
    match held {
        0 => format!("No basalt to fill with. This fill takes {units}."),
        _ => format!("Not enough basalt. This fill takes {units}, the pack holds {held}."),
    }
}

/// Returns what a level dig says once its fill took `units` of basalt from the pack.
pub fn fill_words(units: u16) -> String {
    format!("Filled with {units} basalt")
}

/// Returns true when `pos`, in metres from the centre of planet `body`, lies on the ground `base` keeps
/// whole: its footprint and [`BASE_MARGIN`] around it. A world with no base guards nothing.
pub fn guarded(base: Option<&Base>, body: BodyId, pos: DVec3) -> bool {
    base.is_some_and(|base| base.body == body && base.covers(pos, BASE_MARGIN))
}

/// Returns the stone a pickaxe of `tier` is made of, as its recipe names it.
pub fn pick_stone(tier: u8) -> &'static str {
    match tier {
        0 | 1 => "basalt or flint",
        2 => "copper",
        3 => "siderite",
        4 => "corundum",
        _ => "moissanite or lonsdaleite",
    }
}

/// Returns the refusal of a dig at the depth limit of a pick of `tier`: how deep it digs and how
/// deep the next pick digs, such as "This pick digs to 2.5 m. A copper pickaxe digs to 4.5 m."
pub fn depth_refusal(tier: u8) -> String {
    let next = (tier + 1).min(5);
    let metres = |tier: u8| fixed(dig_depth_limit(tier), 1);
    let held = match tier {
        0 => format!("Bare hands dig to {} m.", metres(0)),
        _ => format!("This pick digs to {} m.", metres(tier)),
    };
    let deeper = if dig_depth_limit(next).is_finite() {
        format!("digs to {} m", metres(next))
    } else {
        "digs as deep as you like".to_string()
    };
    format!("{held} A {} pickaxe {deeper}.", pick_stone(next))
}

/// Returns the words that refuse a dig, or nothing when it may go on: at the depth limit of the
/// held tier `have`, how deep that pick digs; into a stone that needs tier `need`, the pick it
/// needs. The depth comes first, as a pick at its limit digs nothing at all.
pub fn refusal(depth: f32, have: u8, need: u8) -> Option<String> {
    if depth >= dig_depth_limit(have) {
        return Some(depth_refusal(have));
    }
    (have < need).then(|| format!("Too hard! Needs {}", tier_name(need)))
}
