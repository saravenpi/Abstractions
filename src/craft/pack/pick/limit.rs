//! The words of the two gates of a dig: a pick that digs no deeper, and a stone too hard for it.

use super::tier::{dig_depth_limit, tier_name};
use crate::ui::units::fixed;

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
