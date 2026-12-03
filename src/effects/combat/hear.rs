//! What starts the marks of a fight: the messages of `crate::combat`. A [`Hit`] leaves the marks
//! of its blow where it landed, an [`Evade`] the lines of a dodge or the flash of a parry, and a
//! heavy [`Swing`] winding up the red glint over the body that swings.

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use super::canvas::Canvas;
use super::fx::Fx;
use super::look::{kept, of_hit};
use super::moves::{dodge, glint, parry};
use super::spark::shed;
use super::tune::LIFT;
use crate::combat::{Evade, Hit, Phase, Swing};
use crate::effects::Puff;
use crate::settings::{Flashes, Persistent, Settings};
use crate::sim::PlayerId;
use crate::space::{Anchor, up};

/// The settings, if loaded.
type Prefs<'w> = Option<Res<'w, Persistent<Settings>>>;

/// The anchor, if any: the up of a place comes from it.
type Ground<'w> = Option<Res<'w, Anchor>>;

/// Returns true when the flashes setting asks for every flash; true when no settings are loaded.
fn full(prefs: &Prefs) -> bool {
    prefs
        .as_deref()
        .is_none_or(|settings| settings.gameplay.flashes == Flashes::Full)
}

/// Returns the up at render position `at`: from the anchor, or +Y without one.
fn up_at(ground: &Ground, at: Vec3) -> Vec3 {
    ground.as_deref().map_or(Vec3::Y, |anchor| up(anchor, at))
}

/// Starts the marks of every blow that landed, at its contact point, along the way out of the
/// struck surface: its sparks as glowing streaks of the soft sheet, the rest on the canvas.
pub fn hits(
    mut hits: MessageReader<Hit>,
    (mut fx, mut puffs): (ResMut<Fx>, MessageWriter<Puff>),
    (prefs, ground): (Prefs, Ground),
    canvas: Single<&Transform, With<Canvas>>,
) {
    let (full, origin) = (full(&prefs), canvas.translation);
    for hit in hits.read() {
        let axis = hit.normal.normalize_or(Vec3::Y);
        let seed = hit
            .at
            .to_array()
            .map(f32::to_bits)
            .iter()
            .fold(0, |a, b| a ^ b);
        let place = (hit.at, axis, up_at(&ground, hit.at));
        let plan = shed(kept(of_hit(hit), full), place, seed, &mut |p| {
            puffs.write(p);
        });
        fx.place(plan, (hit.at - origin, axis), None);
    }
}

/// Starts the lines of every dodge, which follow the body, and the flash of every parry, at the
/// chest of the body that parried.
pub fn evades(
    mut evades: MessageReader<Evade>,
    (mut fx, prefs): (ResMut<Fx>, Prefs),
    canvas: Single<&Transform, With<Canvas>>,
    (bodies, ground): (Query<&GlobalTransform>, Ground),
) {
    let (full, origin) = (full(&prefs), canvas.translation);
    for evade in evades.read() {
        let (by, parried) = match evade {
            Evade::Dodge { by } => (*by, false),
            Evade::Parry { by, .. } => (*by, true),
        };
        let Ok(body) = bodies.get(by) else {
            continue;
        };
        let at = body.translation();
        let axis = up_at(&ground, at);
        match parried {
            true => fx.place(kept(parry(), full), (at + axis * LIFT - origin, axis), None),
            false => fx.place(dodge(), (at - origin, axis), Some(by)),
        }
    }
}

/// Returns the top of the body at `at` whose drawn parts are `children`, along `axis`: the highest
/// point of their bounds, or [`LIFT`] over its feet when it has none.
fn crown(
    (at, axis): (Vec3, Vec3),
    children: Option<&Children>,
    parts: &Query<(&GlobalTransform, &Aabb)>,
) -> Vec3 {
    let height = children
        .into_iter()
        .flatten()
        .filter_map(|child| parts.get(*child).ok())
        .map(|(placed, bounds)| {
            let centre = placed.transform_point(Vec3::from(bounds.center));
            let reach = Vec3::from(bounds.half_extents) * placed.scale();
            (centre - at).dot(axis) + reach.max_element()
        })
        .fold(LIFT, f32::max);
    at + axis * height
}

/// Returns true when `by` is the body of the robot of this machine, a child of the local player:
/// its own windups warn nobody.
fn own(by: Option<&ChildOf>, players: &Query<&PlayerId>) -> bool {
    by.is_some_and(|of| {
        players
            .get(of.parent())
            .is_ok_and(|id| *id == PlayerId::LOCAL)
    })
}

/// The bodies with their drawn parts and their players, and the bounds of every drawn part.
type Swingers<'w, 's> = (
    Query<
        'w,
        's,
        (
            &'static GlobalTransform,
            Option<&'static Children>,
            Option<&'static ChildOf>,
        ),
    >,
    Query<'w, 's, (&'static GlobalTransform, &'static Aabb)>,
    Query<'w, 's, &'static PlayerId>,
);

/// Starts the glint over every other body that winds up a heavy blow, or the warning of one a guard
/// cannot parry, at the top of its drawn parts.
pub fn swings(
    mut swings: MessageReader<Swing>,
    mut fx: ResMut<Fx>,
    canvas: Single<&Transform, With<Canvas>>,
    (bodies, parts, players): Swingers,
    ground: Ground,
) {
    let origin = canvas.translation;
    for swing in swings.read() {
        let warns = swing.heavy || !swing.parryable;
        if !warns || !matches!(swing.phase, Phase::Windup) {
            continue;
        }
        let Ok((body, children, of)) = bodies.get(swing.by) else {
            continue;
        };
        if own(of, &players) {
            continue;
        }
        let at = body.translation();
        let axis = up_at(&ground, at);
        let top = crown((at, axis), children, &parts);
        fx.place(glint(!swing.parryable), (top - origin, axis), None);
    }
}
