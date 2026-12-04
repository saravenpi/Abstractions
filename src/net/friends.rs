//! The other players as markers, in their own colour and under their name: at the robot drawn
//! here this frame when there is one, so the name stays over its head in a seat of a moving
//! hull or on its deck, else at the newest place its records gave, on another body or in
//! another system. The compass, the minimap and the map read them from [`Markers`].

use abstractions_net::wire;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::Players;
use super::link::{Link, Receive};
use super::state::{Bodies, Place, Pose, Remotes};
use crate::computer::{Atlas, Target};
use crate::map::palette::player_color;
use crate::menus::{Marker, MarkerKind, MarkerPlace, MarkerSet, Markers};
use crate::ship::ShipSet;
use crate::sim::PlayerId;
use crate::space::{Anchor, Clock, Frame, Placed};
use crate::universe::Universe;

/// The puppets of the other robots and what they hang from: each with its local pose, its
/// parent and, when it is placed, its pose in the anchor frame.
type Hangs<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        Option<&'static ChildOf>,
        Option<&'static Placed>,
    ),
>;

/// How many parents a puppet is followed up to a placed one: a robot, its seat, its hull.
const DEPTH: usize = 4;

/// What the markers of the other players are placed with.
type World<'w> = (
    ResMut<'w, Bodies>,
    Res<'w, Clock>,
    Option<Res<'w, Universe>>,
    Option<Res<'w, Anchor>>,
);

/// Returns where a thing at `pos` in the wire `frame` is shown: on its body in the turning
/// frame of that body, or in the frame of its star.
fn place(
    bodies: &mut Bodies,
    (frame, pos): (wire::Frame, DVec3),
    time: f64,
) -> Option<MarkerPlace> {
    let pose = Pose {
        pos,
        vel: DVec3::ZERO,
        rot: DQuat::IDENTITY,
    };
    match frame {
        wire::Frame::Surface(body) => Some(MarkerPlace::Body(body, pos)),
        wire::Frame::Around(body) => bodies
            .convert(pose, Place::from(frame), Place::Surface(body), time)
            .map(|pose| MarkerPlace::Body(body, pose.pos)),
        wire::Frame::System(star) => Some(MarkerPlace::Star(star, pos)),
    }
}

/// Returns where the puppet `entity` is drawn this frame, in the anchor frame: its own pose when
/// it is placed, else its place on the placed hull it hangs from, through the seat between. The
/// pose of a placed hull is the one of this frame, while its `Transform` is still the last one.
pub(super) fn drawn(hangs: &Hangs, entity: Entity) -> Option<DVec3> {
    let mut local = DVec3::ZERO;
    let mut at = entity;
    for _ in 0..DEPTH {
        let (transform, parent, placed) = hangs.get(at).ok()?;
        if let Some(placed) = placed {
            return Some(placed.pos + placed.rot * local);
        }
        local = transform.transform_point(local.as_vec3()).as_dvec3();
        at = parent?.parent();
    }
    None
}

/// Returns the marker place of the point `at` of the anchor frame `frame`: on its body, in its
/// star frame, or in the anchor frame itself.
fn anchored(frame: Frame, at: DVec3) -> MarkerPlace {
    match frame {
        Frame::Surface(body) => MarkerPlace::Body(body, at),
        Frame::System(star) => MarkerPlace::Star(star, at),
        Frame::Galaxy(_) => MarkerPlace::Anchor(at),
    }
}

/// Reveals the star and galaxy of `frame` in `atlas` without marking it changed once known.
fn reveal(atlas: &mut Option<ResMut<Atlas>>, frame: wire::Frame) {
    let star = match frame {
        wire::Frame::Surface(body) | wire::Frame::Around(body) => body.star,
        wire::Frame::System(star) => star,
    };
    let needed = atlas.as_deref().is_some_and(|known| {
        !known.visited(Target::Galaxy(star.galaxy)) || !known.visited(Target::Star(star))
    });
    if needed && let Some(known) = atlas.as_deref_mut() {
        known.visit(Target::Galaxy(star.galaxy));
        known.visit(Target::Star(star));
    }
}

/// Writes `place` into the marker of the player `owner` named `name`, adding it the first time.
/// A marker already there is rewritten in place, so nothing is allocated once it exists.
fn mark(markers: &mut Markers, owner: u32, name: &str, place: MarkerPlace) {
    let own = |marker: &&mut Marker| marker.kind == MarkerKind::Friend && marker.owner == owner;
    if let Some(marker) = markers.0.iter_mut().find(own) {
        marker.place = place;
        if marker.label != name {
            name.clone_into(&mut marker.label);
        }
        return;
    }
    markers.0.push(Marker {
        kind: MarkerKind::Friend,
        place,
        color: player_color(owner),
        label: name.to_owned(),
        owner,
    });
}

/// Rewrites the marker of every other player at its robot as drawn this frame, or at the newest
/// place its records gave, and takes away the markers of the players who left.
pub fn fill(
    (remotes, players): (Res<Remotes>, Res<Players>),
    world: World,
    mut markers: ResMut<Markers>,
    mut atlas: Option<ResMut<Atlas>>,
    hangs: Hangs,
) {
    let (mut bodies, clock, universe, anchor) = world;
    let Some(universe) = universe.as_deref() else {
        return;
    };
    bodies.sync(universe);
    for (player, at) in remotes.whereabouts() {
        reveal(&mut atlas, at.0);
        let puppet = remotes.robots.get(&player).and_then(|robot| robot.puppet);
        let seen = puppet
            .and_then(|puppet| drawn(&hangs, puppet))
            .zip(anchor.as_deref());
        let seen = seen.map(|(pos, anchor)| anchored(anchor.frame, pos));
        let Some(place) = seen.or_else(|| place(&mut bodies, at, clock.seconds)) else {
            continue;
        };
        let named = players.0.iter().find(|(id, _)| *id == player.0);
        mark(
            &mut markers,
            player.0,
            named.map_or("", |(_, name)| name),
            place,
        );
    }
    let here = |marker: &Marker| remotes.knows(PlayerId(marker.owner));
    markers
        .0
        .retain(|marker| marker.kind != MarkerKind::Friend || here(marker));
}

/// Takes away the markers of the other players once the session is over.
pub fn clear(mut markers: ResMut<Markers>) {
    if markers
        .0
        .iter()
        .any(|marker| marker.kind == MarkerKind::Friend)
    {
        markers.clear_kind(MarkerKind::Friend);
    }
}

/// Registers the markers of the other players: filled while linked, once the hulls and the
/// puppets are placed for this frame, cleared after.
pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            fill.after(Receive)
                .after(ShipSet::Report)
                .run_if(resource_exists::<Link>),
            clear.run_if(not(resource_exists::<Link>)),
        )
            .in_set(MarkerSet::Fill)
            .distributive_run_if(resource_exists::<Markers>),
    );
}
