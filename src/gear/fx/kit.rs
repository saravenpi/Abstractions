//! Shared meshes and materials of the flight effects: one handle per kind, built once.

use bevy::prelude::*;

/// Radius and height of the unit nozzle flare.
const FLARE_SIZE: (f32, f32) = (0.5, 1.0);

/// Everything the flight effects draw with.
#[derive(Resource, Debug, Clone)]
pub struct Kit {
    /// Unit cone for the nozzle flares, tip up.
    pub cone: Handle<Mesh>,
    /// Additive material whose colour and alpha come from the vertices: the ribbons.
    pub glow: Handle<StandardMaterial>,
    /// Nozzle flares.
    pub flare: Handle<StandardMaterial>,
}

/// Returns an unlit, fog-free, two-sided material of `color`. Colours above 1 are HDR and bloom.
fn unlit(color: Color, alpha_mode: AlphaMode) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        alpha_mode,
        unlit: true,
        fog_enabled: false,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Builds the shared meshes and materials once at startup.
pub fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut add = |color, mode| materials.add(unlit(color, mode));
    commands.insert_resource(Kit {
        cone: meshes.add(Cone::new(FLARE_SIZE.0, FLARE_SIZE.1)),
        glow: add(Color::WHITE, AlphaMode::Add),
        flare: add(Color::linear_rgba(6.0, 3.0, 0.9, 0.85), AlphaMode::Add),
    });
}
