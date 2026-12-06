//! Tests that only real water fogs the view: a camera below sea level where the sea is not drawn,
//! in a hole dug on land or inside the shore, gets no underwater pass, so the screen never turns
//! the teal of the sea there.

use std::sync::Arc;

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::gauge::{Murk, Swell, read};
use crate::space::{Anchor, Frame};
use crate::universe::Universe;
use crate::world::{Globe, Planet};

/// Returns the underwater pass of a camera `depth` metres below the sea level of the home planet
/// of seed 7, over the water surface `swell`.
fn below(depth: f64, swell: Swell) -> Murk {
    let universe = Universe::new(7);
    let body = universe.home();
    let spec = universe.planet(body);
    let planet = Planet {
        body,
        globe: Arc::new(Globe::of(&spec)),
        day_seconds: spec.day_seconds,
    };
    let anchor = Anchor {
        frame: Frame::Surface(body),
        origin: DVec3::Y * (planet.globe.radius() - depth),
        rotation: DQuat::IDENTITY,
        flat: false,
    };
    read(&anchor, &planet, Vec3::ZERO, swell)
}

/// Two metres below sea level where the sea is not drawn nothing is under water; in the sea at
/// the same depth the camera is submerged.
#[test]
fn a_dry_camera_below_sea_level_gets_no_murk() {
    let dry = below(2.0, Swell::default());
    assert_eq!(dry.under, 0.0, "{dry:?}");
    assert!(!dry.submerged() && dry.density == 0.0);
    let sea = below(
        2.0,
        Swell {
            height: 0.0,
            wet: true,
        },
    );
    assert!(sea.submerged(), "{sea:?}");
}
