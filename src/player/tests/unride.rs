//! A body put down off the hull it rode, as stepping out of the ship puts it: the hull no longer
//! carries it.

use bevy::prelude::*;

use super::climbing::{FLOOR, walk};
use super::riding::{aloft, fly, ridden, straight};
use super::stage::body;
use crate::player::place;
use crate::sim::PlayerId;

/// A body that rode a hull, put on the ground 30 m away from it, rides nothing and stays where
/// it was put: the hull never carries it back to where it stood on the deck.
#[test]
fn a_body_put_off_its_hull_stays_put() {
    let (mut app, hull) = aloft();
    fly((&mut app, hull), (&straight(0.0), 0.0), (0, 10));
    assert_eq!(ridden(&mut app), Some(hull));
    place(app.world_mut(), Vec3::new(0.0, FLOOR, 30.0), Vec3::NEG_Z);
    walk(&mut app, 0.0, 2);
    let (transform, ..) = body(&mut app, PlayerId::LOCAL);
    assert_eq!(ridden(&mut app), None);
    let off = transform.translation.with_y(0.0).distance(Vec3::Z * 30.0);
    assert!(off < 0.1, "{}", transform.translation);
}
