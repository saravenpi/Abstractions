//! What the controller reads of the world on a step: the time, the planet, the air, the ground
//! under a body and the hulls it can ride, and the move and slide that takes it through them.

use std::time::Duration;

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::asks::Intents;
use super::flight::{Air, clearance, density};
use super::floor::Floor;
use super::ground::{Ground, MIN_GROUND_NORMAL, guard_slide, probe};
use super::ride::Decks;
use super::sea::above_sea;
use super::surface::Bare;
use super::walk::Step;
use crate::condition::{Condition, Stamina};
use crate::gear::liquid_density;
use crate::space::{Anchor, altitude, local_gravity};
use crate::wind::{Thickness, Wind};
use crate::world::{Chunks, Terrain};

/// Longest simulated frame, to survive hitches.
const MAX_DT: f32 = 0.05;

/// Services the controller needs besides the player query.
#[derive(SystemParam)]
pub(super) struct Env<'w, 's> {
    time: Res<'w, Time>,
    pub(super) anchor: Res<'w, Anchor>,
    terrain: Res<'w, Terrain>,
    wind: Option<Res<'w, Wind>>,
    air: Option<Res<'w, Thickness>>,
    burden: Option<Res<'w, crate::craft::Burden>>,
    body: Option<Res<'w, Condition>>,
    stamina: Option<Res<'w, Stamina>>,
    slide: MoveAndSlide<'w, 's>,
    pub(super) query: SpatialQuery<'w, 's>,
    floor: Floor<'w, 's>,
    chunks: Option<Res<'w, Chunks>>,
    /// The hulls a body can ride.
    pub(super) decks: Decks<'w, 's>,
}

impl<'w, 's> Env<'w, 's> {
    /// Returns the planet's own ground, which a body of `shape` stands on where no collider is
    /// loaded around it.
    pub(super) fn bare<'a>(&'a self, shape: (&'a Collider, Quat)) -> Bare<'a, 'w, 's> {
        Bare {
            anchor: &self.anchor,
            terrain: &self.terrain,
            floor: &self.floor,
            chunks: self.chunks.as_deref(),
            shape,
        }
    }

    /// Returns ground under a body via downward shape cast or bare terrain fallback.
    pub(super) fn ground(
        &self,
        (collider, at): (&Collider, &Transform),
        tilt: Quat,
        filter: &SpatialQueryFilter,
    ) -> Option<Ground> {
        probe(&self.query, collider, at, tilt, filter)
            .or_else(|| self.bare((collider, at.rotation)).ground(at.translation))
    }

    /// Reads the per-frame values of a body at render position `at` that is asked `asks`.
    pub(super) fn step(&self, at: Vec3, asks: &Intents) -> Step {
        let globe = self.terrain.globe();
        let body = self.body.as_deref().copied().unwrap_or_default();
        Step {
            dt: self.time.delta_secs().min(MAX_DT),
            time: self.time.elapsed_secs(),
            view: asks.view(),
            height: altitude(&self.anchor, globe, at),
            afloat: above_sea(&self.anchor, globe, at),
            gravity: local_gravity(&self.anchor, globe, at).length(),
            air: self.air.as_deref().map_or(1.0, |air| air.0),
            pace: self.burden.as_deref().map_or(1.0, |burden| burden.pace)
                * body.pace()
                * self.stamina.as_deref().map_or(1.0, Stamina::pace),
            body,
        }
    }

    /// Reads air density, horizontal tangent wind, sole clearance and flight inputs at `at`.
    pub(super) fn air(
        &self,
        (at, down): (Vec3, Vec3),
        grounded: bool,
        filter: &SpatialQueryFilter,
        step: &Step,
    ) -> Air {
        let free = match grounded {
            true => 0.0,
            false => clearance(&self.query, at, down, filter),
        };
        let wind = self.wind.as_deref().map_or(Vec3::ZERO, Wind::velocity);
        Air {
            density: density(self.terrain.globe(), step.height),
            wind: wind.with_y(0.0),
            clearance: free,
            look: step.view.direction(),
            aim: Vec2::new(step.view.yaw, step.view.pitch),
            gravity: step.gravity,
            liquid: liquid_density(self.terrain.globe().record()),
        }
    }

    /// Moves a body at `from` by `velocity`, given in render axes, for `dt` seconds, sliding
    /// along what it meets, and over bare ground never under it. Also returns whether it met
    /// something too steep to stand on.
    pub(super) fn moved(
        &self,
        (collider, from): (&Collider, &Transform),
        (velocity, dt): (Vec3, f32),
        on_foot: Option<bool>,
        filter: &SpatialQueryFilter,
    ) -> (MoveAndSlideOutput, bool) {
        let up = from.rotation * Vec3::Y;
        let mut steep = false;
        let mut out = self.slide.move_and_slide(
            collider,
            from.translation,
            from.rotation,
            velocity,
            Duration::from_secs_f32(dt),
            &MoveAndSlideConfig::default(),
            filter,
            |mut hit| {
                steep |= hit.normal.dot(up) < MIN_GROUND_NORMAL;
                if let Some(grounded) = on_foot {
                    guard_slide(&mut hit, up, grounded);
                }
                MoveAndSlideHitResponse::Accept
            },
        );
        self.bare((collider, from.rotation))
            .keep(from.translation, &mut out);
        (out, steep)
    }
}
