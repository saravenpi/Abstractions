//! What the hurt layer hears: the blows the robot of this machine takes, whoever struck them, and
//! the moment its shield breaks. A dodged blow sends no [`Hit`], so it shows nothing.

use bevy::prelude::*;

use super::aim::{bearing, source};
use super::felt::Felt;
use super::manner::Manner;
use crate::avatar::Own;
use crate::combat::Hit;
use crate::condition::{Condition, Shield};
use crate::render::GameCamera;
use crate::settings::{Persistent, Settings};

/// The settings, or nothing in a rig that has none.
pub type Saved<'w> = Option<Res<'w, Persistent<Settings>>>;

/// Returns the manner the settings of `saved` ask for.
pub fn manner(saved: &Saved) -> Manner {
    Manner::of(saved.as_deref().map(|kept| &**kept))
}

/// Returns the way the camera looks and the top of its view, from the camera when there is one,
/// else from the body at `body`.
fn look(places: &Query<&GlobalTransform>, camera: Option<Entity>, body: Entity) -> (Vec3, Vec3) {
    let eye = camera.and_then(|camera| places.get(camera).ok());
    eye.or_else(|| places.get(body).ok())
        .map_or((Vec3::NEG_Z, Vec3::Y), |eye| {
            (eye.forward().as_vec3(), eye.up().as_vec3())
        })
}

/// Shows an arc for every blow on the robot of this machine, toward its attacker or along the
/// normal of the blow, and the red edge for a heavy one that took integrity. Keeps the integrity
/// it last read, so a blow is weighed by what it took.
pub fn hear(
    mut hits: MessageReader<Hit>,
    own: Own,
    (places, cameras): (Query<&GlobalTransform>, Query<Entity, With<GameCamera>>),
    (condition, saved): (Res<Condition>, Saved),
    mut felt: ResMut<Felt>,
) {
    let manner = manner(&saved);
    let now = condition.integrity();
    let lost = (felt.whole - now).max(0.0);
    felt.whole = now;
    let body = own.body().map(|(_, body)| body);
    let Some(body) = body.filter(|_| manner.strength > 0.0) else {
        hits.clear();
        return;
    };
    let view = look(&places, cameras.iter().next(), body);
    let up = places
        .get(body)
        .map_or(Vec3::Y, |placed| placed.up().as_vec3());
    for hit in hits.read().filter(|hit| hit.on == body) {
        let by = places.get(hit.by).ok().map(GlobalTransform::translation);
        let way = source(hit.at, hit.normal, by);
        felt.mark(bearing(way, view, up), hit.weight, hit.guarded);
        if !hit.guarded {
            felt.pulse(lost, hit.weight, manner);
        }
    }
}

/// Shows the crack when the shield of the robot breaks: it held charge when last read and holds
/// none now.
pub fn shield(shield: Res<Shield>, saved: Saved, mut felt: ResMut<Felt>) {
    let broke = felt.shield > 0.0 && shield.max > 0.0 && shield.now <= 0.0;
    felt.shield = shield.now;
    if broke && manner(&saved).strength > 0.0 {
        felt.crack();
    }
}
