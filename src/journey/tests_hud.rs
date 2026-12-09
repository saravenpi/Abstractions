//! Tests of the quest tracker of the HUD: it hides with the setting, without control and once
//! the quests are over; it writes the current step; it follows the rules of the HUD; and it
//! stands clear of the compass, the crosshair, the minimap and the hotbar.

use bevy::prelude::*;
use bevy::text::FontSize;
use bevy_persistent::StorageFormat;

use super::hud::{StepName, TOP, Tracker, WIDTH, fill, show, spawn, visible};
use super::progress::Progress;
use super::quest::CHAIN;
use crate::settings::{GuideHints, Persistent, Settings};
use crate::ui::{KeyName, OverWorld, Role, spell, theme};

/// Width in pixels of the compass at the top centre of the HUD.
const COMPASS: f32 = 360.0;

/// Side in pixels of the minimap in the top right corner of the HUD.
const MINIMAP: f32 = 160.0;

/// The smallest window the interface is laid out in, in logical pixels.
const SMALLEST: Vec2 = Vec2::new(960.0, 540.0);

/// Returns default settings stored in a scratch file of their own.
fn settings(tag: &str) -> Persistent<Settings> {
    let dir = format!("abstractions-journey-hud-{}-{tag}", std::process::id());
    Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(std::env::temp_dir().join(dir).join("settings.toml"))
        .default(Settings::default())
        .build()
        .expect("settings in a scratch file")
}

/// Returns an app with the tracker spawned, shown as if the player had control when `control`.
fn app(tag: &str, control: bool) -> App {
    let mut app = App::new();
    let showing = (move || control).pipe(show);
    app.init_resource::<Progress>()
        .insert_resource(settings(tag))
        .add_systems(Startup, spawn)
        .add_systems(Update, (fill, spell, showing).chain());
    app.update();
    app
}

/// Returns whether the tracker of `app` is shown.
fn shown(app: &mut App) -> bool {
    let mut roots = app
        .world_mut()
        .query_filtered::<&Visibility, With<Tracker>>();
    let visibility = roots.single(app.world()).expect("one tracker");
    *visibility == Visibility::Inherited
}

/// The notice is briefly by default, and setting it to Never hides the tracker; Always shows it.
#[test]
fn the_tracker_hides_with_the_setting() {
    assert_eq!(
        Settings::default().gameplay.guide_hints,
        GuideHints::Briefly
    );
    let mut app = app("setting", true);
    assert!(shown(&mut app));
    let mut settings = app.world_mut().resource_mut::<Persistent<Settings>>();
    settings.gameplay.guide_hints = GuideHints::Never;
    app.update();
    assert!(!shown(&mut app));
    let mut settings = app.world_mut().resource_mut::<Persistent<Settings>>();
    settings.gameplay.guide_hints = GuideHints::Always;
    app.update();
    assert!(shown(&mut app));
}

/// Without control, under a menu or a full screen, the tracker is hidden; and once every step
/// is met it has nothing to say and hides.
#[test]
fn the_tracker_hides_without_control_and_when_over() {
    assert!(visible(true, GuideHints::Briefly, true));
    assert!(!visible(false, GuideHints::Briefly, true) && !visible(true, GuideHints::Never, true));
    assert!(!visible(true, GuideHints::Briefly, false));
    let mut covered = app("covered", false);
    assert!(!shown(&mut covered));
    let mut app = app("over", true);
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress
        .done
        .extend(CHAIN.iter().map(|step| step.node.to_string()));
    app.update();
    assert!(!shown(&mut app));
}

/// The tracker names the current step and follows it when a step is met.
#[test]
fn the_tracker_writes_the_current_step() {
    let mut app = app("step", true);
    let mut names = app.world_mut().query_filtered::<&Text, With<StepName>>();
    let first = names.single(app.world()).expect("a name").0.clone();
    assert_eq!(first, "Step 1 of 27: The plan");
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress.done.insert(CHAIN[0].node.to_string());
    app.update();
    let next = names.single(app.world()).expect("a name").0.clone();
    assert_eq!(next, "Step 2 of 27: Armed");
}

/// The tracker is a HUD element: under a root over the world, with no panel behind it, no
/// border, and every text of it at the small size. Every node carries a `BackgroundColor`,
/// which Bevy requires, so a panel is a fill that is not the clear default. The keycap of the
/// key the step names is the one fill: it is the key, not a panel.
#[test]
fn the_tracker_follows_the_hud_rules() {
    let mut app = app("rules", true);
    let world = app.world_mut();
    let mut roots = world.query_filtered::<Entity, (With<Tracker>, With<OverWorld>)>();
    assert_eq!(roots.iter(world).count(), 1);
    let mut fills = world.query_filtered::<&BackgroundColor, Without<KeyName>>();
    let clear = |fill: &BackgroundColor| *fill == BackgroundColor::DEFAULT;
    assert!(fills.iter(world).all(clear), "the tracker has no panel");
    let mut fonts = world.query::<&TextFont>();
    let px = |font: &TextFont| match font.font_size {
        FontSize::Px(size) => size,
        _ => 0.0,
    };
    let sizes: Vec<f32> = fonts.iter(world).map(px).collect();
    let small = |size: &f32| *size == Role::Small.size() || *size == theme::ICON;
    assert!(sizes.len() >= 3 && sizes.iter().all(small), "{sizes:?}");
    let mut nodes = world.query::<&Node>();
    assert!(nodes.iter(world).all(|node| node.border == UiRect::DEFAULT));
}

/// In the smallest window the tracker stands on the left edge, under the top row, left of the
/// compass and of the crosshair, and above the hotbar and what stands over it.
#[test]
fn the_tracker_is_clear_of_the_rest_of_the_hud() {
    let (left, right) = (theme::HUD_EDGE, theme::HUD_EDGE + WIDTH);
    let (top, bottom) = (TOP, TOP + 3.0 * theme::LINE_SMALL);
    let middle = SMALLEST / 2.0;
    assert!(left % 4.0 == 0.0 && TOP % 4.0 == 0.0 && WIDTH % 4.0 == 0.0);
    assert!(right + theme::S5 <= middle.x, "clear of the crosshair");
    assert!(
        top >= theme::HUD_EDGE + MINIMAP,
        "under the top row of the HUD"
    );
    assert!(right <= middle.x - COMPASS / 2.0 || top >= theme::HUD_EDGE + 2.0 * theme::S6);
    assert!(
        right <= SMALLEST.x - theme::HUD_EDGE - MINIMAP,
        "left of the minimap"
    );
    let hotbar = SMALLEST.y - theme::HUD_EDGE - crate::craft::ui::hotbar::SIDE - theme::S5;
    assert!(
        bottom <= hotbar - theme::LINE_SMALL,
        "above the hotbar and its prompt"
    );
}
