//! Baking the far bodies: each solid planet and moon of a star system gets the texture of its real
//! surface, baked off the main thread, coarse when the camera enters the system and finer as the
//! body grows on the screen. Until the first one is ready the body shows the flat colour of its
//! class.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once};

use super::material::BodyMaterial;
use super::surface::{Kind, bytes, image, layer};
use crate::render::air::Air;
use crate::universe::{PlanetClass, PlanetSpec};
use crate::world::Globe;
use crate::world::globe::Face;
use crate::world::globe::far::{Ball, SIDES, Tally, ball, face};

/// Texture coordinates that mark the cloud shell; the ground has none.
pub const SHELL_UV: [f32; 2] = [2.0, 2.0];

/// Frames to wait between adding baked images to `Assets<Image>` and binding them to the
/// material, so the upload budget finishes moving both textures before the old ones drop.
pub(super) const UPLOAD_WAIT: u8 = 3;

/// A bake of one level of [`SIDES`] being done: the level and its task.
type Pending = (usize, Task<Baked>);

/// Finished textures waiting for GPU upload before binding onto `BodyMaterial`.
pub(super) struct Staged {
    /// Baked level in [`SIDES`].
    level: usize,
    /// Mean colour, sea and glow for the far dot.
    ball: Ball,
    /// Uploaded handles waiting to bind.
    textures: Textures,
    /// Remaining wait frames before binding.
    wait: u8,
}

/// The two textures of a baked level: the colour and sea of the surface, and the tilt of its relief.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Textures {
    /// The colour in sRGB and the share of sea in alpha.
    pub(super) colour: Handle<Image>,
    /// How far the ground leans from level, in the axes fixed to the body.
    pub(super) relief: Handle<Image>,
}

/// The baked surface of a solid body: the textures of the levels baked so far, the bake under
/// way, and the globe they are read from once the first bake has built it.
#[derive(Component)]
pub(super) struct Surface {
    /// The body.
    spec: PlanetSpec,
    /// Its globe, once built.
    globe: Option<Arc<Globe>>,
    /// The textures of each level of [`SIDES`], once baked.
    pub(super) held: [Option<Textures>; SIDES.len()],
    /// Finished textures waiting for GPU upload before binding onto the material.
    pub(super) staged: Option<Staged>,
    /// The bake under way.
    task: Option<Pending>,
}

/// A baked level: the globe it was read from, its textures, and what the body shows as a dot.
pub(super) struct Baked {
    /// The globe.
    globe: Arc<Globe>,
    /// The colour of the six faces with its mipmaps.
    image: Image,
    /// The relief of the six faces with its mipmaps.
    relief: Image,
    /// The mean colour, sea and glow of the surface.
    pub(super) ball: Ball,
}

/// Returns the radius of the cloud shell of `body` in metres, halfway up its cloud band, or
/// nothing for a body whose class or whose band has no clouds.
pub fn shell_radius(body: &PlanetSpec) -> Option<f64> {
    let cloudy = Air::of(&body.record).clouds > 0.0 && body.cloud_top > body.cloud_base;
    cloudy.then_some(body.radius + 0.5 * (body.cloud_base + body.cloud_top))
}

/// Returns true when `body` is solid and has a cloud shell, drawn as a body of its own.
pub fn cloudy(body: &PlanetSpec) -> bool {
    body.record.class != PlanetClass::GasGiant && shell_radius(body).is_some()
}

/// Bakes level `level` of [`SIDES`] of `globe`, or of the globe of `spec` built first, the six
/// faces on tasks of their own, each encoded to bytes on its task so its numbers are let go there.
pub(super) async fn bake(spec: PlanetSpec, globe: Option<Arc<Globe>>, level: usize) -> Baked {
    let globe = globe.unwrap_or_else(|| Arc::new(Globe::of(&spec)));
    let pool = AsyncComputeTaskPool::get();
    let side = SIDES[level];
    let faces = Face::ALL.map(|at| {
        let globe = globe.clone();
        pool.spawn(async move {
            let map = face(&globe, at, side);
            (
                Tally::from(&map),
                [Kind::Colour, Kind::Relief].map(|kind| layer(&map, kind)),
            )
        })
    });
    let mut tallies = Vec::with_capacity(faces.len());
    let [mut colour, mut relief] = [
        Vec::with_capacity(bytes(side)),
        Vec::with_capacity(bytes(side)),
    ];
    for task in faces {
        let (tally, [paint, lean]) = task.await;
        tallies.push(tally);
        colour.extend(paint);
        relief.extend(lean);
    }
    Baked {
        ball: ball(&globe, &tallies),
        image: image(colour, side, Kind::Colour),
        relief: image(relief, side, Kind::Relief),
        globe,
    }
}

impl Surface {
    /// Starts baking the coarsest level of `body` off the main thread, or nothing for a gas giant,
    /// which has no ground and keeps its bands.
    pub(super) fn start(body: &PlanetSpec) -> Option<Self> {
        if body.record.class == PlanetClass::GasGiant {
            return None;
        }
        let mut surface = Self {
            spec: body.clone(),
            globe: None,
            held: default(),
            staged: None,
            task: None,
        };
        surface.ask(0);
        Some(surface)
    }

    /// Starts baking `level` when neither it nor a finer one is held, nothing else bakes or waits
    /// for upload and, past the first level, the globe is built.
    pub(super) fn ask(&mut self, level: usize) {
        let ready = level == 0 || self.globe.is_some();
        let held = self.held[level..].iter().any(Option::is_some);
        if held || self.task.is_some() || self.staged.is_some() || !ready {
            return;
        }
        let task = bake(self.spec.clone(), self.globe.clone(), level);
        self.task = Some((level, AsyncComputeTaskPool::get().spawn(task)));
    }

    /// Returns the finest textures held, if any.
    pub(super) fn finest(&self) -> Option<Textures> {
        self.held.iter().rev().flatten().next().cloned()
    }

    /// Lets go of every level over `level`.
    pub(super) fn keep(&mut self, level: usize) {
        if self.staged.as_ref().is_some_and(|s| s.level > level) {
            self.staged = None;
        }
        for held in self.held.iter_mut().skip(level + 1) {
            *held = None;
        }
    }
}

/// Stages finished textures in `Assets<Image>` for `UPLOAD_WAIT` frames before binding them to
/// `BodyMaterial`, so the per-frame GPU upload budget never drops textures mid-swap.
pub(super) fn finish(
    mut baking: Query<(&mut Surface, &MeshMaterial3d<BodyMaterial>)>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<BodyMaterial>>,
) {
    for (mut surface, handle) in &mut baking {
        if let Some(s) = surface.staged.as_mut().filter(|s| s.wait > 0) {
            s.wait -= 1;
        } else if let Some(staged) = surface.staged.take() {
            surface.held[staged.level] = Some(staged.textures.clone());
            if surface.finest().as_ref() == Some(&staged.textures)
                && let Some(mut mat) = materials.get_mut(&handle.0)
            {
                mat.baked(&surface.spec, &staged.ball, staged.textures);
            }
        } else if let Some(baked) = surface
            .task
            .as_mut()
            .and_then(|(_, t)| block_on(poll_once(t)))
        {
            let level = surface.task.take().map_or(0, |(l, _)| l);
            let colour = images.add(baked.image);
            let relief = images.add(baked.relief);
            surface.globe = Some(baked.globe);
            let textures = Textures { colour, relief };
            surface.staged = Some(Staged {
                level,
                ball: baked.ball,
                textures,
                wait: UPLOAD_WAIT,
            });
        }
    }
}
