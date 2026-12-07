//! The plain one-sentence description of each setting, shown under the list while its row has
//! the focus.

use super::field::Field;

/// The line shown when no graphics row is focused: what costs the most.
pub const COSTS: &str = "Costs most: render distance, shadows, ambient occlusion, shadow distance.";

/// Returns the description of a graphics setting, with what it costs, or an empty line for a
/// field that is not one.
pub fn describe(field: Field) -> &'static str {
    match field {
        Field::RenderDistance => "How far the ground is drawn. The biggest cost on a weak GPU.",
        Field::RenderScale => "Renders the 3D view at a share of window size. Lower runs faster.",
        Field::AntiAliasing => "Smooths jagged edges. SMAA is sharpest, FXAA is faster.",
        Field::LightingQuality => {
            "Sets every visual quality option at once. Change one and it reads Custom."
        }
        Field::Shadows => "Sun and moon shadows. Costs a lot. Every light stays on without them.",
        Field::ShadowDetail => "How sharp shadows are. Ultra uses 4K maps and costs more.",
        Field::ShadowDistance => "How far shadows reach. Each step out adds a shadow pass.",
        Field::AmbientOcclusion => {
            "Darkens creases and corners near you. Costs a lot. Applies at the next load."
        }
        Field::Bloom => "A soft glow round very bright lights. Costs little.",
        Field::Clouds => "Clouds in the sky.",
        Field::CloudShadows => "Clouds shade the ground as they pass. Enabled on Ultra.",
        Field::AutoExposure => "The view adapts to bright and dark as an eye does. Costs nothing.",
        Field::WhiteBalance => {
            "The view adapts its white to the colour of the light. Costs nothing."
        }
        Field::LocalShadows => "The helmet lamp casts shadows. Costs a lot. Ultra only.",
        Field::WaterGlint => "Sun and moon glint on the sea, not only the sky. Costs little.",
        Field::WaterReflections => {
            "Robot, ship and animals mirrored in calm water. One small pass near water."
        }
        Field::GrassDensity => "How many blades of grass stand near you. High costs the most.",
        _ => "",
    }
}

/// Returns the description of a setting of the game, the interface or the crosshair, or an
/// empty line for another one.
fn describe_play(field: Field) -> &'static str {
    match field {
        Field::CheckUpdates => "Looks for a newer release each time the game starts.",
        Field::Blood => "Blood when an animal or the robot is hit. Off keeps every other effect.",
        Field::DebugLog => "More detail in the log file beside the worlds, from the next start.",
        Field::Interface => {
            "Size of the HUD and the menus together. Small is below the size we recommend."
        }
        Field::HudSize => "Size of the HUD over the game only. The menus keep the interface size.",
        Field::WorldMarkers => "Minimal keeps the course, the active pin and friends.",
        Field::CrosshairSize => "Shown over sky, water and a cave. The usual size is 100%.",
        Field::CrosshairColour => "Edged white reads over any ground. The usual one is soft white.",
        Field::Toasts => "Important keeps warnings, achievements and discoveries.",
        Field::QuestTracker => "The current quest step and what to do, at the left of the view.",
        Field::SmallLife => "Swarms, flutterers, glows and crawlers near you. Off draws none.",
        Field::Combat => "How hard blows land on you and how soon animals stagger.",
        Field::Outline => "A thin line around what you aim at. Off keeps the prompt line.",
        Field::ReduceMotion => {
            "Stills title pictures, sliding notices and the hurt edge. Thins dust and static."
        }
        Field::Hitstop => "The short freeze when a blow lands. Zero turns it off.",
        Field::ScreenShake => {
            "Every camera shake: blows, stomps, hitstop, rough air. Off has none."
        }
        Field::Flashes => "Reduced: no white flash, red pulse or black dropout covers the picture.",
        Field::HitIndicators => "Arcs at the edge point where a blow came from. Red is harm.",
        _ => "",
    }
}

/// Returns the description of a setting of the mouse, the camera or the window, or an empty
/// line for another one.
fn describe_view(field: Field) -> &'static str {
    match field {
        Field::Sensitivity => "How far the view turns for one move of the mouse.",
        Field::InvertY => "Pushing the mouse forward looks down instead of up.",
        Field::ViewFoot => "First or third person while on foot. The view key switches it too.",
        Field::ViewShip => "Cockpit or chase view in the ship. The view key switches it too.",
        Field::HeadBob => "The view sways with each step in first person. Off holds it level.",
        Field::AutoFollow => "The camera turns back behind the robot when it moves.",
        Field::SpeedFx => "The wider view and the streaks at high speed. Zero turns them off.",
        Field::Fov => "How wide the view is, in degrees. Wider shows more and bends the edges.",
        Field::Vsync => "Ties the frame rate to the screen. Off can tear the picture.",
        Field::Fullscreen => "Fills the screen without a window frame.",
        Field::ShowFps => "Prints the frames per second in a corner.",
        _ => "",
    }
}

/// Returns the description of a setting of the sound, or an empty line for another one.
fn describe_sound(field: Field) -> &'static str {
    match field {
        Field::Master => "The volume of everything.",
        Field::Music => "The volume of the music alone.",
        Field::Effects => "The volume of steps, tools, engines, weather and animals.",
        Field::Range => "Night makes loud and quiet sounds closer, for low volume or speakers.",
        Field::Mono => "Plays the same sound in both ears. For one ear or one speaker.",
        Field::CompanionVoice => "How often the companion speaks.",
        Field::VoiceVolume => "The volume of the other players' voices.",
        Field::OpenMic => "Sends your voice whenever you speak, with no key held.",
        Field::Microphone => "The microphone your voice comes from.",
        _ => "",
    }
}

/// Returns the description of a setting that is not a graphics one, or an empty line for a
/// graphics setting and for a key.
pub fn describe_general(field: Field) -> &'static str {
    let said = [
        describe_play(field),
        describe_view(field),
        describe_sound(field),
    ];
    said.into_iter().find(|line| !line.is_empty()).unwrap_or("")
}

/// Returns the one sentence that says what a setting does, whatever its tab, or an empty line
/// for a key: its row names the action.
pub fn described(field: Field) -> &'static str {
    match describe(field) {
        "" => describe_general(field),
        said => said,
    }
}
