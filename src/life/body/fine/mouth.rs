//! Lower jaws and beaks. A jaw hangs forward along -Y of its frame with its top towards -Z: a trough
//! with a row of teeth on each rim, gums and a tongue. A beak is two curved mandibles, hooked by the
//! diet: most for those that tear carrion, least for those that drink nectar.

use bevy::math::{Quat, Vec2, Vec3};

use super::Look;
use super::coat::Coat;
use super::forms::round;
use super::math::{ease, shade};
use super::pipe::{Bow, oval, pipe};
use super::sheet::Skin;
use super::teeth::Row;
use crate::life::Guild;
use crate::life::body::Part;

/// Linear RGB colour of the gums and the floor of a mouth.
const GUM: [f32; 3] = [0.4, 0.1, 0.1];

/// Linear RGB colour of a tongue.
const TONGUE: [f32; 3] = [0.62, 0.2, 0.22];

/// The rings of a jaw from its hinge to its chin: share of its length, and scale of the ring.
const JAW: [(f32, f32); 9] = [
    (0.0, 0.0),
    (0.02, 0.7),
    (0.12, 1.0),
    (0.3, 1.0),
    (0.5, 1.0),
    (0.7, 1.0),
    (0.85, 1.0),
    (0.95, 0.8),
    (1.0, 0.0),
];

/// Returns the half width and half depth of the jaw `part` at the share `u` of its length.
fn girth(part: &Part, u: f32) -> Vec2 {
    let half = Vec2::new(part.size.x, part.size.z) * 0.5;
    half * Vec2::new(1.0 - 0.45 * u.powf(1.5), 1.0 - 0.4 * u)
}

/// Returns the near skin of the lower jaw `part`: its trough in the colours of `coat` with the floor
/// of the mouth on top, a tongue, and five teeth on each rim with one long fang.
pub fn jaw(look: &Look, part: &Part, coat: &Coat) -> Skin {
    let long = part.size.y;
    let ring = |&(u, scale): &(f32, f32)| {
        let half = girth(part, u) * scale;
        let axes = [Vec3::X * half.x, Vec3::Z * half.y];
        oval(14, Vec3::NEG_Y * long * u, axes, 3.0)
    };
    let rings: Vec<Vec<Vec3>> = JAW.iter().map(ring).collect();
    let mut skin = Skin::default();
    let first = skin.tube(&rings, look.tile);
    skin.paint(first, |p, n| match n.z < -0.6 && p.y < -0.1 * long {
        true => GUM,
        false => coat.tone(p, n),
    });
    tongue(look, part, &mut skin);
    fangs(look, part, &mut skin);
    skin
}

/// Adds the teeth of the jaw `part` to `skin`: five on each rim, the fourth a long fang, hooked
/// towards the throat. Each is rooted under the rim, inside the jaw, so its open root never shows.
fn fangs(look: &Look, part: &Part, skin: &mut Skin) {
    let row = Row {
        axis: Vec3::NEG_Z,
        hook: Vec3::Y,
        thick: 0.045 * part.size.x,
        tile: look.tile,
    };
    let spots = [-1.0, 1.0].into_iter().flat_map(|side: f32| {
        (0..5).map(move |i| {
            let u = 0.4 + 0.13 * i as f32;
            let half = girth(part, u);
            let root = Vec3::new(side * 0.7 * half.x, -part.size.y * u, -0.7 * half.y);
            (root, part.size.z * if i == 3 { 0.45 } else { 0.22 })
        })
    });
    row.set(skin, spots);
}

/// Adds the tongue of the jaw `part` to `skin`: a flat lobe on the floor of the mouth.
fn tongue(look: &Look, part: &Part, skin: &mut Skin) {
    let half = Vec3::new(0.27 * part.size.x, 0.36 * part.size.y, 0.15 * part.size.z);
    let mut lobe = Skin::default();
    let first = lobe.tube(&round(half, 10, 2.0), look.tile);
    lobe.paint(first, |_, _| TONGUE);
    let at = Vec3::new(0.0, -0.52 * part.size.y, -0.37 * part.size.z);
    skin.join(&lobe, (at, Quat::IDENTITY));
}

/// Adds one mandible of a beak to `skin`: a cone along `bow`, `size` wide and deep at its root, in the
/// colours of `coat`, darker towards the tip of a beak `long` metres long.
fn mandible(skin: &mut Skin, (bow, size): (Bow, Vec2), (look, coat): (&Look, &Coat), long: f32) {
    let wide = |u: f32| size * (1.0 - u).max(0.0).powf(0.6);
    let mut rings = pipe(&bow.path(8), Vec3::X, 12, wide);
    rings.insert(0, vec![bow.from; 12]);
    let first = skin.tube(&rings, look.tile);
    skin.paint(first, |p, n| {
        shade(coat.tone(p, n), 1.0 - 0.35 * ease(-p.y / long.max(1e-3)))
    });
}

/// Returns the near skin of the beak `part`: an upper mandible that arches and hooks down over a
/// shorter lower one, hooked by the diet.
pub fn beak(look: &Look, part: &Part, coat: &Coat) -> Skin {
    let (wide, long, deep) = (0.5 * part.size.x, part.size.y, 0.5 * part.size.z);
    let hook = match look.species.role.guild {
        Guild::Scavenger => 0.75,
        Guild::Frugivore => 0.5,
        Guild::Nectar => 0.08,
        _ => 0.3,
    };
    let bow = |from: f32, bend: Vec3, (length, curl): (f32, f32)| Bow {
        from: Vec3::Z * from * deep,
        axis: Vec3::NEG_Y,
        bend,
        length,
        curl,
    };
    let upper = (
        bow(-0.25, Vec3::Z, (long, hook)),
        Vec2::new(wide, 0.62 * deep),
    );
    let under = bow(0.4, Vec3::NEG_Z, (0.8 * long, 0.4 * hook + 0.05));
    let mut skin = Skin::default();
    mandible(&mut skin, upper, (look, coat), long);
    mandible(
        &mut skin,
        (under, Vec2::new(0.85 * wide, 0.36 * deep)),
        (look, coat),
        long,
    );
    skin
}
