//! What stands on the roof of the habitat: the air unit, a vent, the whip of the quantum link with
//! its pulsing light, and the ceiling lights of the three rooms under it.

use bevy::prelude::*;

use super::{ROOMS, SIZE, THICK};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, DARK, TRIM};

/// Where the whip stands on the roof, right and back of the centre, and its height in metres.
const WHIP: (Vec2, f32) = (Vec2::new(5.8, -3.4), 1.8);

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

/// Adds the light under the ceiling of each room, and the lamp it casts its light from.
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
    }
}

/// Draws the fittings of the roof and the ceiling lights.
pub fn build(draft: &mut Draft) {
    units(draft);
    whip(draft);
    cabinets(draft);
    lights(draft);
}
