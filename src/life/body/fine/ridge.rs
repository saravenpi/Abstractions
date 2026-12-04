//! The near look of a dorsal ridge: each blade a smooth cone or leaf that curls back a little, darker
//! towards its tip, on the line from its base to the tip of its far blade, so its reach is the same.

use bevy::math::{Vec2, Vec3};

use super::Look;
use super::coat::Coat;
use super::math::{ease, shade};
use super::pipe::{Bow, pipe};
use super::sheet::Skin;
use crate::life::body::Part;
use crate::life::body::ridge::tune::CURL;
use crate::life::body::ridge::{Blade, blades};

/// Points around a blade.
const SIDES: usize = 10;

/// Straight spans along a blade.
const STEPS: usize = 8;

/// Returns the rings of the near skin of `blade`: a closed base, then rings along its curled line that
/// narrow to its tip.
fn rings(blade: &Blade) -> Vec<Vec<Vec3>> {
    let axis = blade.tip - blade.base;
    let bow = Bow {
        from: blade.base,
        axis: axis.normalize_or(Vec3::NEG_Y),
        bend: Vec3::Z.reject_from(axis).normalize_or(Vec3::Z),
        length: axis.length(),
        curl: CURL,
    };
    let half: Vec2 = blade.half;
    let mut rings = pipe(&bow.path(STEPS), Vec3::X, SIDES, |u| half * blade.wide(u));
    rings.insert(0, vec![blade.base; SIDES]);
    rings
}

/// Returns the near skin of the ridge `part` of the species of `look`, painted with `coat`.
pub fn near(look: &Look, part: &Part, coat: &Coat) -> Skin {
    let mut skin = Skin::default();
    for blade in blades(part) {
        skin.tube(&rings(&blade), look.tile);
    }
    let tall = part.size.y.max(1e-3);
    skin.paint(0, |p, n| {
        shade(coat.tone(p, n), 1.0 - 0.35 * ease(-p.y / tall))
    });
    skin
}
