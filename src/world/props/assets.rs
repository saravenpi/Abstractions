//! Builds the material that every world mesh shares, from the colour lookup and the light and season
//! textures.

use bevy::prelude::*;

use super::PropAssets;
use crate::world::colormap;
use crate::world::ground::{Daylit, GroundMaterial, place_map, season_map};

impl PropAssets {
    /// Builds the material around the color lookup texture and the texture of its light.
    pub fn new(materials: &mut Assets<GroundMaterial>, images: &mut Assets<Image>) -> Self {
        let base = StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(images.add(colormap::image())),
            perceptual_roughness: 0.95,
            reflectance: 0.05,
            ..default()
        };
        let place = images.add(place_map());
        let season = images.add(season_map());
        let extension = Daylit {
            place: place.clone(),
            turf: default(),
            season: season.clone(),
            ..default()
        };
        let material = materials.add(GroundMaterial { base, extension });
        Self {
            material,
            place,
            season,
        }
    }
}
