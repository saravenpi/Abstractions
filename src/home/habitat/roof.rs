//! What stands on the roof of the habitat: the air unit, a vent, the radiator, two mushroom vents, the
//! cable tray, the whip of the quantum link with its pulsing light, and the ceiling lights of the three
//! rooms under it, each in its housing.

use bevy::prelude::*;

use super::{ROOMS, SIZE, THICK};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, DARK, TRIM};

/// Where the whip stands on the roof, right and back of the centre, and its height in metres.
const WHIP: (Vec2, f32) = (Vec2::new(5.8, -3.4), 1.8);

/// The radiator on the roof: the middle of its two upright panels, the gap between them, and the length,
/// height and thickness of a panel, in metres.
const RADIATOR: (Vec2, f32, Vec3) = (Vec2::new(-5.3, 2.2), 0.5, Vec3::new(0.05, 0.8, 2.2));

/// Where the two mushroom vents stand on the roof, right and back of the centre.
const VENTS: [Vec2; 2] = [Vec2::new(-1.6, 2.9), Vec2::new(2.0, -2.6)];

/// Width in metres of the rim of the housing of a ceiling light, and how far it hangs under the ceiling.
const HOUSING: (f32, f32) = (0.05, 0.09);

/// Length, drop under the ceiling and width in metres of the light of a room.
const LIGHT: Vec3 = Vec3::new(1.2, 0.06, 0.3);

/// Adds the air unit with its grille, and the vent.
fn units(draft: &mut Draft) {
    let top = SIZE.y + THICK.3;
    draft.deck(
        Vec3::new(3.0, top, 1.0),
        Vec3::new(4.6, top + 0.55, 2.2),
        BEVEL,
    );
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(3.15, top + 0.55, 1.15),
            Vec3::new(4.45, top + 0.58, 2.05),
            DARK,
        );
    });
    draft.deck(
        Vec3::new(-4.6, top, -2.0),
        Vec3::new(-3.6, top + 0.2, -1.0),
        TRIM,
    );
}

/// Adds the whip of the quantum link on its foot, with the light that pulses at its tip.
fn whip(draft: &mut Draft) {
    let roof = |up: f32| Vec3::new(WHIP.0.x, SIZE.y + THICK.3 + up, WHIP.0.y);
    draft.draw(|soup| {
        soup.slab(
            roof(0.0) - Vec3::new(0.2, 0.0, 0.2),
            roof(0.08) + Vec3::new(0.2, 0.0, 0.2),
            TRIM,
        );
        soup.beam(roof(0.0), roof(WHIP.1), 0.03, DARK);
    });
    let (tip, half) = (roof(WHIP.1 + 0.06), Vec3::splat(0.06));
    draft.light(Glow::Pulse, tip - half, tip + half);
}

/// Adds the two cabinets that hang on the outer walls, where the cables of the yard plug in: the
/// batteries of the solar panels on the back wall, and the junction of the mast on the west wall.
fn cabinets(draft: &mut Draft) {
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(-4.6, 0.2, -4.95),
            Vec3::new(-3.4, 1.6, -4.5),
            TRIM,
        );
        soup.slab(Vec3::new(-7.4, 0.2, 1.6), Vec3::new(-7.0, 0.9, 2.4), TRIM);
    });
}

/// Adds the hardware of the roof: the radiator of the heat pumps on its rails, two mushroom vents, and the
/// cable tray from the air unit to the foot of the whip.
fn hardware(draft: &mut Draft) {
    let top = SIZE.y + THICK.3;
    let (at, gap, panel) = RADIATOR;
    draft.draw(|soup| {
        for dz in [-0.8, 0.8] {
            let z = at.y + dz;
            soup.slab(
                Vec3::new(at.x - 0.5, top, z - 0.04),
                Vec3::new(at.x + 0.5, top + 0.2, z + 0.04),
                DARK,
            );
        }
        for dx in [-gap * 0.5, gap * 0.5] {
            let middle = Vec3::new(at.x + dx, top + 0.2 + panel.y * 0.5, at.y);
            soup.slab(middle - panel * 0.5, middle + panel * 0.5, TRIM);
        }
        for vent in VENTS {
            let foot = Vec3::new(vent.x, top, vent.y);
            soup.drum(foot, 0.11, 0.32, BEVEL);
            soup.drum(foot + Vec3::Y * 0.32, 0.19, 0.07, TRIM);
        }
        let tray = [
            Vec3::new(4.6, top + 0.04, 1.6),
            Vec3::new(5.8, top + 0.04, 1.6),
            Vec3::new(5.8, top + 0.04, -3.1),
        ];
        for pair in tray.windows(2) {
            soup.beam(pair[0], pair[1], 0.04, DARK);
        }
    });
}

/// Adds the light under the ceiling of each room in its housing, a rim of metal round the lit panel, and
/// the lamp it casts its light from.
fn lights(draft: &mut Draft) {
    let rooms = [
        (-SIZE.x * 0.5 + ROOMS.0) * 0.5,
        (ROOMS.0 + ROOMS.1) * 0.5,
        (ROOMS.1 + SIZE.x * 0.5) * 0.5,
    ];
    for x in rooms {
        let half = Vec3::new(LIGHT.x * 0.5, 0.0, LIGHT.z * 0.5);
        let under = Vec3::new(x, SIZE.y, 0.0);
        draft.light(Glow::Room, under - half - Vec3::Y * LIGHT.y, under + half);
        draft.lamp(Glow::Room, under - Vec3::Y * 0.45);
        let rim = Vec3::new(HOUSING.0, 0.0, HOUSING.0);
        let (lo, hi) = (under - half - rim - Vec3::Y * HOUSING.1, under + half + rim);
        draft.furnish(|soup| {
            soup.slab(lo, Vec3::new(hi.x, hi.y, lo.z + HOUSING.0), TRIM);
            soup.slab(Vec3::new(lo.x, lo.y, hi.z - HOUSING.0), hi, TRIM);
            soup.slab(lo, Vec3::new(lo.x + HOUSING.0, hi.y, hi.z), TRIM);
            soup.slab(Vec3::new(hi.x - HOUSING.0, lo.y, lo.z), hi, TRIM);
        });
    }
}

/// Draws the fittings of the roof and the ceiling lights.
pub fn build(draft: &mut Draft) {
    units(draft);
    whip(draft);
    cabinets(draft);
    hardware(draft);
    lights(draft);
}
