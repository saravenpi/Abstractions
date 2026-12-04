//! The string of a held bow: the bow is drawn again as its string comes back, a few steps from
//! rest to the full draw, with the arrow on the string while one is loaded.

use bevy::prelude::*;

use super::super::super::own::Own;
use super::{GunModel, Skins, WieldedGun};
use crate::craft::Pack;
use crate::craft::gun::{GunKind, GunState};
use crate::craft::model::guns::bow;
use crate::craft::model::mesh::dress;

/// The steps a draw is shown in, from rest to full.
const STEPS: f32 = 8.0;

/// How a held bow is drawn now.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strung {
    /// The step of its draw, 0 at rest to [`STEPS`].
    step: u8,
    /// True with an arrow on its string.
    nocked: bool,
}

/// The held bows, with how each is drawn now, its parts and its paints.
type Bows<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Strung>,
        Option<&'static Children>,
        &'static Skins,
    ),
    With<GunModel>,
>;

/// The pack and the state of the gun of the local robot.
type Hands<'w> = (Option<Res<'w, Pack>>, Option<Res<'w, GunState>>);

/// Returns how the bow of the local robot is drawn: the share of its full draw its trigger was held
/// for, with an arrow while one is loaded. Without a pack or a state it rests, an arrow nocked.
fn drawn((pack, state): &Hands) -> Strung {
    let full = GunKind::Bow.stats().charge.max(f32::EPSILON);
    let share = state.as_deref().map_or(0.0, |state| state.charge / full);
    let loaded = pack
        .as_deref()
        .and_then(Pack::held_gun)
        .map(|gun| gun.loaded > 0);
    Strung {
        step: (share.clamp(0.0, 1.0) * STEPS).round() as u8,
        nocked: loaded.unwrap_or(true),
    }
}

/// Draws every held bow again when its string moved a step or its arrow came or went. The bow of
/// another player rests with an arrow nocked.
pub fn string(
    mut commands: Commands,
    (own, hands): (Own, Hands),
    bodies: Query<(Entity, &WieldedGun)>,
    guns: Bows,
) {
    let mine = own.body().map(|(_, body)| body);
    let rest = Strung {
        step: 0,
        nocked: true,
    };
    for (body, wielded) in bodies.iter().filter(|(_, gun)| gun.kind == GunKind::Bow) {
        let Ok((now, parts, skins)) = guns.get(wielded.entity) else {
            continue;
        };
        let want = if mine == Some(body) {
            drawn(&hands)
        } else {
            rest
        };
        if now == Some(&want) {
            continue;
        }
        for part in parts.into_iter().flatten() {
            commands.entity(*part).despawn();
        }
        let tris = bow(f32::from(want.step) / STEPS, want.nocked);
        dress(&mut commands, wielded.entity, tris, skins.0.clone());
        commands.entity(wielded.entity).insert(want);
    }
}
