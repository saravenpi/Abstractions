//! The material of a body seen from afar: a glowing star, or a planet lit by its star as the ground
//! is, drawn from the baked texture of its real surface once that is ready.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::bake::{Textures, shell_radius};
use super::tune::OCCLUDERS;
use super::veil::top;
use crate::render::SeasonUniform;
use crate::render::clouds::CELL;
use crate::render::daylight::PlaceUniform;
use crate::universe::PlanetSpec;
use crate::world::globe::far::Ball;

/// Uniform block read by `bodies.wesl`. Every field is a `vec4` so the layout never needs padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct BodyUniform {
    /// Linear colour in xyz. For a star, the linear colour of its light at a luminance of 1 and in
    /// w the luminance of the centre of its disc in cd/m2, in the game scale; 0 for any other body.
    pub color: Vec4,
    /// Unit vector from the body toward its star, in render axes, and in w the angular radius of
    /// that star seen from the body, in radians: the disc the shadows of [`Self::occluders`] cover.
    pub light: Vec4,
    /// Linear colour the body gives off on top of the light it receives, night side included.
    pub ember: Vec4,
    /// Spin axis in render axes, and in w the number of bands of a gas giant, 0 for any other body.
    pub axis: Vec4,
    /// Linear colour of the dark belts of a gas giant, and in w the phase of its bands. For a star,
    /// its limb darkening `a` and `b` in x and y, and the diameter of a granule and of a supergranule
    /// in z and w, in radii of the star.
    pub tone: Vec4,
    /// Unit vector toward the storm of a gas giant in render axes, and in w the cosine of its radius.
    /// For a star, the time in lives of a granule, a supergranule and a spot in x, y and z, each
    /// wrapped, and in w the share of its surface its spots cover.
    pub storm: Vec4,
    /// Linear colour of the storm of a gas giant. For a star, the RMS contrast of its granulation in
    /// x, the brightening of its facular network at the limb in y, and its seed from 0 to 1 in z.
    pub spot: Vec4,
    /// Inner and outer radius of the rings in planet radii and their density, 0 without rings.
    pub rings: Vec4,
    /// In x the radius in metres the cloud shell is drawn at this frame, in z how much of the
    /// baked surface shows, from 0 for a dot in its mean colour to 1 for a disc, and 0 until the
    /// ball is baked; in w the cells of the cloud noise along the radius of the cloud shell.
    pub map: Vec4,
    /// Linear light the flat sea of the baked surface gives off by itself, and in w 1 once the
    /// surface texture is baked.
    pub glow: Vec4,
    /// Linear colour of the light of the star times its illuminance in lux, as the sun light of
    /// the ground has it in space, and in w 1 while the clouds show, 0 without clouds and
    /// until the cover map is ready.
    pub sun: Vec4,
    /// Linear colour of the sunlit clouds, and in w how far the cover is read from the first
    /// channel of the cover map toward the second, from 0 to 1.
    pub cloud: Vec4,
    /// First column of the rotation from render axes to the axes fixed to the body, which for a star
    /// turns with it.
    pub fixed_x: Vec4,
    /// Second column of that rotation.
    pub fixed_y: Vec4,
    /// Third column of that rotation.
    pub fixed_z: Vec4,
    /// The turn of the puffs of the clouds round the spin axis, as `weather::drift` gives it.
    pub drift: Vec4,
    /// Render position of the centre of the body this frame, and in w the radius in metres its
    /// ground is drawn at. The shader finds the ball of that size pixel by pixel; at 0 it shades
    /// the facets of the mesh, as it does for a star too small on screen to show its surface.
    pub orb: Vec4,
    /// The hand-over: in x the share of the ball drawn over the world under it, 1 for a body drawn
    /// whole; in y, for the veil alone, the radius, in radii of the ball, of the sphere its depth
    /// stands on, over the highest ground and under the cloud shell, and 0 for any other body, drawn
    /// at the depth of its ball; in z 1 while the body is the one under the camera, lit through the light block of
    /// the ground so the two draws give the same light, and 0 for any other; in w the share of its
    /// cloud shell drawn, which fades in over the band of the hand-over.
    pub veil: Vec4,
    /// The nearest bodies between this one and its star that cast a shadow on it, nearest first:
    /// each as its centre in render axes from the body, in radii of the body, and in w its radius
    /// in the same radii. A slot with no shadow holds zero.
    pub occluders: [Vec4; OCCLUDERS],
}

/// Pipeline key selecting whether depth writes are enabled (disabled for translucent clouds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyKey {
    /// True for the alpha-blended cloud shell around a planet.
    pub clouds: bool,
}

impl From<&BodyMaterial> for BodyKey {
    fn from(material: &BodyMaterial) -> Self {
        Self {
            clouds: material.clouds,
        }
    }
}

/// Material of a star or a far planet, or of the veil or cloud shell of a planet.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default, PartialEq)]
#[bind_group_data(BodyKey)]
pub struct BodyMaterial {
    /// Values for the shader.
    #[uniform(0)]
    pub body: BodyUniform,
    /// The cover map of the body: the broad cover of its cloud field, as a cube texture. The
    /// cloud shell around the planet under the camera reads the same one.
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub cover: Option<Handle<Image>>,
    /// The baked surface of the body: six layers, one per face of its cube sphere, the linear
    /// colour in sRGB and the share of sea in alpha, with mipmaps. Nothing until it is baked.
    #[texture(3, dimension = "2d_array")]
    #[sampler(4)]
    pub surface: Option<Handle<Image>>,
    /// The relief of the body baked with its surface: six layers, the tilt of the ground in the
    /// axes fixed to the body, each component moved from -1 to 1 onto 0 to 1, with mipmaps.
    #[texture(5, dimension = "2d_array")]
    #[sampler(6)]
    pub relief: Option<Handle<Image>>,
    /// The star and the air the body is lit through, so its day and its night are its own and
    /// not those of the camera. All zero, a planet stays unlit and shows only its own glow.
    #[uniform(10)]
    pub place: PlaceUniform,
    /// The season of the planet, which turns the colours of its baked ground as it turns the ground of
    /// the world. All zero, the colours stay as they were baked.
    #[uniform(11)]
    pub season: SeasonUniform,
    /// True for the veil: the ball of the planet under the camera blended over the ground of the
    /// world by the share in `body.veil.x`, drawn after it and before the air around it.
    pub veil: bool,
    /// True for the cloud shell: alpha-blended over the planet surface without writing depth.
    pub clouds: bool,
    /// The radius, in radii of the ball, of the sphere the depth of its veil stands on, see
    /// [`top`]: the veil carries it in `body.veil.y`.
    pub top: f32,
}

impl BodyMaterial {
    /// Turns this material into the one of the baked surface `ball` of `body` drawn from
    /// `textures`: the mean colour and the mean glow of the real surface for the dot, the light
    /// of its sea for the disc, the cloud noise along the radius of its cloud shell, and the height
    /// its veil stands at.
    pub(super) fn baked(&mut self, body: &PlanetSpec, ball: &Ball, textures: Textures) {
        let cells = shell_radius(body).map_or(0.0, |shell| shell as f32 / CELL);
        let uniform = &mut self.body;
        self.top = top(body.radius, ball.peak, shell_radius(body));
        uniform.color = ball.mean.extend(0.0);
        uniform.ember = (ball.glow * ball.sea).extend(0.0);
        uniform.map = Vec4::new(uniform.map.x, 0.0, 0.0, cells);
        uniform.glow = ball.glow.extend(1.0);
        self.show(Some(textures));
    }

    /// Draws the surface from `textures`, or from none.
    pub(super) fn show(&mut self, textures: Option<Textures>) {
        self.surface = textures.as_ref().map(|held| held.colour.clone());
        self.relief = textures.map(|held| held.relief);
    }
}

impl Material for BodyMaterial {
    /// Points at the shader embedded in the binary.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/render/bodies.wesl".into()
    }

    /// Bodies stay out of the depth prepass, like the sky behind them.
    fn enable_prepass() -> bool {
        false
    }

    /// Bodies are opaque; the veil and cloud shells are alpha-blended.
    fn alpha_mode(&self) -> AlphaMode {
        match self.veil || self.clouds {
            true => AlphaMode::Blend,
            false => AlphaMode::Opaque,
        }
    }

    /// Solid planets and veils write depth so stars and rings behind the globe stay hidden;
    /// translucent cloud shells read depth without masking layers behind them.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(!key.bind_group_data.clouds);
        }
        Ok(())
    }

    /// Sorts the veil before planetary cloud shells (both near and far), and cloud shells before
    /// atmospheric halos and foreground effects such as ship exhaust.
    fn depth_bias(&self) -> f32 {
        if self.veil {
            -1.0e10
        } else if self.clouds {
            -1.0e9
        } else {
            0.0
        }
    }
}
