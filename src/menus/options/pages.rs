//! The pages of the settings menu, one for each tab. A page is a column of sections, and a
//! section a title over its rows.

use bevy::prelude::*;

use super::Tab;
use super::field::{Bind, Field};
use super::reset::ship_only;
use super::rows::{binding, reset, stepper, toggle};
use crate::ui::{Icon, rows, section, sections};

/// Marks the container of one tab.
#[derive(Component)]
pub struct Page(pub Tab);

/// Display mode for a page: visible only on the active tab.
pub fn display_for(page: Tab, active: Tab) -> Display {
    if page == active {
        Display::Flex
    } else {
        Display::None
    }
}

/// The container of one tab, shown on its tab only. `content` is a `children!` list of the
/// sections of the page.
pub fn page(tab: Tab, active: Tab, content: impl Bundle) -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        display: display_for(tab, active),
        ..default()
    };
    (Page(tab), node, children![(sections(), content)])
}

/// The lighting rows of the graphics tab.
fn light() -> impl Bundle {
    children![
        toggle("Shadows", Field::Shadows),
        stepper("Shadow detail", Field::ShadowDetail),
        stepper("Shadow distance", Field::ShadowDistance),
        toggle("Lamp shadows", Field::LocalShadows),
        toggle("Ambient occlusion", Field::AmbientOcclusion),
        toggle("Bloom", Field::Bloom),
        toggle("Auto exposure", Field::AutoExposure),
        toggle("White balance", Field::WhiteBalance),
    ]
}

/// Graphics tab: global preset, view resolution and density, light, sky and window.
pub fn graphics(active: Tab) -> impl Bundle {
    let quality = children![stepper("Quality preset", Field::LightingQuality)];
    let view = children![
        stepper("Render scale", Field::RenderScale),
        stepper("Anti-aliasing", Field::AntiAliasing),
        stepper("Render distance", Field::RenderDistance),
        stepper("Field of view", Field::Fov),
        stepper("Grass density", Field::GrassDensity),
    ];
    let sky = children![
        toggle("Clouds", Field::Clouds),
        toggle("Cloud shadows", Field::CloudShadows),
        toggle("Sea glint", Field::WaterGlint),
        toggle("Water reflections", Field::WaterReflections),
    ];
    let display = children![
        toggle("Vsync", Field::Vsync),
        toggle("Fullscreen", Field::Fullscreen),
        toggle("Show FPS", Field::ShowFps),
        reset(Tab::Graphics),
    ];
    let content = children![
        section(Icon::Settings, "Quality", (rows(), quality)),
        section(Icon::Distance, "View", (rows(), view)),
        section(Icon::Light, "Light", (rows(), light())),
        section(Icon::Cloudy, "Sky and sea", (rows(), sky)),
        section(Icon::Monitor, "Display", (rows(), display)),
    ];
    page(Tab::Graphics, active, content)
}

/// Controls tab: the mouse, the camera, the keys used on foot and the row that resets the tab.
pub fn controls(active: Tab) -> impl Bundle {
    let mouse = children![
        stepper("Mouse sensitivity", Field::Sensitivity),
        toggle("Invert Y", Field::InvertY),
    ];
    let camera = children![
        toggle("View on foot", Field::ViewFoot),
        toggle("View in ship", Field::ViewShip),
        toggle("Camera auto-follow", Field::AutoFollow),
    ];
    let keys = Children::spawn((
        SpawnIter(Bind::FOOT.into_iter().map(binding)),
        Spawn(reset(Tab::Controls)),
    ));
    let content = children![
        section(Icon::Mouse, "Mouse", (rows(), mouse)),
        section(Icon::Compass, "Camera", (rows(), camera)),
        section(Icon::Keyboard, "Keys on foot", (rows(), keys)),
    ];
    page(Tab::Controls, active, content)
}

/// Ship tab: the keys used while seated. Boarding and the view key are on the controls tab.
pub fn ship(active: Tab) -> impl Bundle {
    let keys = Children::spawn((SpawnIter(ship_only().map(binding)), Spawn(reset(Tab::Ship))));
    let content = children![section(Icon::Keyboard, "Keys in the ship", (rows(), keys))];
    page(Tab::Ship, active, content)
}

/// General tab: what is neither picture, controls, sound nor comfort.
pub fn general(active: Tab) -> impl Bundle {
    let game = children![
        toggle("Check for updates", Field::CheckUpdates),
        toggle("Blood", Field::Blood),
        toggle("Debug logging", Field::DebugLog),
        stepper("Small life", Field::SmallLife),
        stepper("Fight difficulty", Field::Combat),
        reset(Tab::General),
    ];
    let content = children![section(Icon::Planet, "Game", (rows(), game))];
    page(Tab::General, active, content)
}

/// Audio tab.
pub fn audio(active: Tab) -> impl Bundle {
    let volume = children![
        stepper("Master", Field::Master),
        stepper("Music", Field::Music),
        stepper("Effects", Field::Effects),
    ];
    let output = children![
        stepper("Dynamic range", Field::Range),
        toggle("Mono", Field::Mono),
    ];
    let voices = children![
        stepper("Companion voice", Field::CompanionVoice),
        stepper("Players", Field::VoiceVolume),
        toggle("Open microphone", Field::OpenMic),
        stepper("Microphone", Field::Microphone),
        reset(Tab::Audio),
    ];
    let content = children![
        section(Icon::Volume, "Volume", (rows(), volume)),
        section(Icon::Settings, "Output", (rows(), output)),
        section(Icon::User, "Voices", (rows(), voices)),
    ];
    page(Tab::Audio, active, content)
}
