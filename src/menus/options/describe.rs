//! The plain one-line description of each graphics setting, shown under the list.

use super::field::Field;

/// The line shown when no graphics row is focused: what costs the most.
pub const COSTS: &str = "Costs most: render distance, shadows, ambient occlusion, shadow distance.";

/// Returns the description of a graphics setting, with what it costs, or an empty line for a
/// field that is not one.
pub fn describe(field: Field) -> &'static str {
    match field {
        Field::RenderDistance => "How far the ground is drawn. The biggest cost on a weak GPU.",
        Field::LightingQuality => {
            "Sets every lighting option at once. Change one and it reads Custom."
        }
        Field::Shadows => "Sun and moon shadows. Costs a lot. Every light stays on without them.",
        Field::ShadowDetail => "How sharp shadows are. Low uses a quarter of the memory.",
        Field::ShadowDistance => "How far shadows reach. Each step out adds a shadow pass.",
        Field::AmbientOcclusion => "Darkens creases and corners near the ground. Costs a lot.",
        Field::Bloom => "A soft glow round very bright lights. Costs little.",
        Field::Clouds => "Clouds in the sky.",
        Field::CloudShadows => {
            "Clouds shade the ground as they pass. Opt-in: no preset turns it on."
        }
        Field::AutoExposure => "The view adapts to bright and dark as an eye does. Costs nothing.",
        Field::WhiteBalance => {
            "The view adapts its white to the colour of the light. Costs nothing."
        }
        Field::LocalShadows => "The robot lamp casts shadows. Costs a lot. Ultra only.",
        Field::WaterGlint => "Sun and moon glint on the sea, not only the sky. Costs little.",
        Field::WaterReflections => {
            "Robot, ship and animals mirrored in calm water. One small pass near water."
        }
        _ => "",
    }
}

/// Returns the description of a setting of the general tab, or an empty line for one that has none.
pub fn describe_general(field: Field) -> &'static str {
    match field {
        Field::CheckUpdates => "Looks for a newer release each time the game starts.",
        Field::Interface => "Size of the HUD and the menus together. It applies at once.",
        Field::WorldMarkers => "Minimal keeps the course, the active pin and friends.",
        Field::CrosshairSize => "Shown over sky, water and a cave. The usual size is 100%.",
        Field::CrosshairColour => "Edged white reads over any ground. The usual one is soft white.",
        Field::Toasts => "Important keeps warnings, achievements and discoveries.",
        _ => "",
    }
}
