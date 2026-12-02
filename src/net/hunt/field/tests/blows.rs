//! The blows between robots: the blow a victim takes in, the swing that reaches a body, and the
//! axes a round or a burst goes out in.

use abstractions_net::log::PlayerId as Wired;
use abstractions_net::wire::{Act, Blow as Told};
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::super::duel::reach;
use super::super::hits::{net_axes, upright};
use super::rig::{acts, app, written};
use crate::avatar::Avatar;
use crate::avatar::blow::Blow;
use crate::craft::gun::RobotStruck;
use crate::net::hunt::Echoes;
use crate::player::Player;
use crate::sim::PlayerId;
use crate::space::{Anchor, Frame};
use crate::universe::BodyId;

/// Returns an anchor on a round planet whose render origin lies on its equator, where the local up is
/// render +X and not +Y.
fn aside() -> Anchor {
    Anchor {
        frame: Frame::Surface(BodyId::default()),
        origin: DVec3::new(6_000_000.0, 0.0, 0.0),
        rotation: DQuat::IDENTITY,
        flat: false,
    }
}

/// A blow told to the victim becomes the blow of an animal in render space, from the body of the
/// robot, in the frame whose Y is the local up.
#[test]
fn a_blow_on_this_robot_is_written_as_a_blow() {
    let (mut app, _) = app();
    let player = app
        .world_mut()
        .spawn((Player, PlayerId::LOCAL, Transform::from_xyz(0.0, 10.0, 0.0)))
        .id();
    app.world_mut().spawn((Avatar, ChildOf(player)));
    let told = Told {
        victim: Wired(3),
        at: [0.0, 0.5, 0.2],
        joules: 30.0,
        cut: true,
        dir: [0.0, 0.0, -1.0],
        momentum: 6.0,
    };
    app.world_mut()
        .resource_mut::<Echoes>()
        .blows
        .push((Wired(1), told));
    app.update();
    let [blow] = written::<Blow>(&app)[..] else {
        panic!("one blow");
    };
    assert_eq!((blow.joules, blow.cut, blow.momentum), (30.0, true, 6.0));
    assert!(blow.at.distance(Vec3::new(0.0, 10.5, 0.2)) < 1e-3);
    assert!(blow.dir.distance(Vec3::NEG_Z) < 1e-3);
}

/// A blade enters the body of a robot where it passes nearest to its middle, and misses it past the
/// radius of the body.
#[test]
fn a_blade_reaches_the_body_it_passes_through() {
    let blade = [Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, 0.5)];
    let hit = reach(blade, Vec3::new(0.3, 0.0, 0.0));
    assert!(hit.is_some_and(|at| at.distance(Vec3::new(0.0, 0.0, 0.5)) < 1e-4));
    assert!(reach(blade, Vec3::new(2.0, 0.0, 0.0)).is_none());
}

/// Off the pole the helper turns the local up into the Y of the network, and a direction along render
/// +Y, which is level there, into a level one.
#[test]
fn net_axes_put_the_local_up_on_y() {
    let anchor = aside();
    let up = Vec3::from(net_axes(&anchor, Vec3::ZERO, Vec3::X));
    assert!(up.distance(Vec3::Y) < 1e-3, "{up}");
    let level = Vec3::from(net_axes(&anchor, Vec3::ZERO, Vec3::Y));
    assert!(
        level.y.abs() < 1e-3 && (level.length() - 1.0).abs() < 1e-3,
        "{level}"
    );
}

/// A burst beside a robot where the local up is not render +Y goes out in the axes of the network,
/// and the victim, turning it back at its own place, is pushed away from the burst.
#[test]
fn a_blast_off_the_pole_pushes_away_from_it() {
    let (mut app, script) = app();
    let anchor = aside();
    app.insert_resource(anchor);
    let (body, blast) = (Vec3::ZERO, Vec3::new(0.0, -2.0, 0.0));
    let away = (body - blast).normalize();
    app.world_mut().write_message(RobotStruck {
        victim: Wired(5),
        body,
        at: body,
        dir: away,
        joules: 50.0,
        cut: false,
        momentum: 7.0,
    });
    app.update();
    let all = acts(&script);
    let [Act::Blow(sent)] = all.as_slice() else {
        panic!("one blow");
    };
    assert_eq!((sent.victim, sent.at), (Wired(5), [0.0; 3]));
    let pushed = upright(&anchor, body) * Vec3::from(sent.dir);
    assert!(pushed.distance(away) < 1e-3, "{pushed} against {away}");
    assert!(Vec3::from(sent.dir).distance(away) > 0.5);
}
