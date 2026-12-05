//! The interface library: the camera, the theme, the fonts, the icons, the backdrop, and the
//! few things every screen is built from. Everything a screen needs is in this module, one
//! name for one thing.
//!
//! The primitives:
//!
//! - [`text`] and [`label`]: text of a [`Role`] (`Title`, `Heading`, `Body`, `Small`), coloured
//!   by a token or a [`Tone`]. The role sets the size and the line height. `label` is one line.
//! - [`line`]: things side by side. It centres its boxes and stands its texts on one baseline,
//!   whatever their roles. [`spacer`] pushes what follows to the far end.
//! - [`column`]: things one under the other, a gap of the spacing scale apart.
//! - [`page`]: a full screen, with its heading, content and footer zones. [`root`] is a bare
//!   full screen and the one overlay.
//! - [`glass`] and [`glass_card`]: the two surfaces, a panel and a card on it.
//! - [`icon`]: a picture on its 24 pixel square.
//!
//! The components (buttons, rows, sections, the controls of the kit, key hints, empty states,
//! tooltips, toasts) are built from these and from each other. A key is always a keycap:
//! [`key_cap`] beside an action, [`key_words`] in a sentence, [`key_face`] for one key a system
//! writes. Never write the name of a key as plain text.
//!
//! The rule: screens compose components. A screen never sets a font size, a line height or
//! the alignment of text across a row. A test reads the code of every screen for it
//! (`source_tests.rs`), and another walks the pages for texts off their baseline.
//!
//! ```ignore
//! fn resume(world: &str) -> impl Bundle {
//!     let words = children![
//!         ui::icon(Icon::Play, Tone::Plain),
//!         ui::label("Continue", Role::Body, Tone::Plain),
//!         ui::label(world, Role::Small, Tone::Muted),
//!         ui::spacer(),
//!         ui::key_cap(KeyCode::Enter),
//!     ];
//!     ui::item_with(0, (ui::Line(Role::Body), Node::default(), words))
//! }
//! ```

mod backdrop;
mod backdrop_frame;
#[cfg(test)]
mod baseline_rig;
#[cfg(test)]
mod baseline_tests;
mod camera;
#[cfg(test)]
mod camera_tests;
mod chrome;
#[cfg(test)]
mod color_rig;
pub mod crosshair;
mod focus;
mod font;
#[cfg(test)]
mod font_rig;
mod fps;
mod glass;
#[cfg(test)]
mod glass_rig;
mod icon;
#[cfg(test)]
mod icon_tests;
mod item;
mod key_line;
mod keycap;
mod keys;
#[cfg(test)]
mod keys_tests;
mod kit;
mod line;
mod list;
#[cfg(test)]
mod measure_rig;
mod meter;
pub mod motion;
mod page;
mod reveal;
mod role;
#[cfg(test)]
mod role_tests;
mod rounded;
#[cfg(test)]
mod rounded_tests;
#[cfg(test)]
mod rules_tests;
mod scroll;
mod section;
mod shade;
#[cfg(test)]
mod shade_tests;
pub mod sign;
mod sound;
#[cfg(test)]
mod source_tests;
mod state;
mod style;
mod table;
#[cfg(test)]
mod tests_panel;
#[cfg(test)]
mod tests_tone;
mod text;
pub mod theme;
#[cfg(test)]
mod theme_tests;
mod tile;
mod toast;
mod tooltip;
mod typing;
pub mod units;
mod widgets;

pub use backdrop::{Backdrop, Blurred, backdrop_luminance, contrast, warm_up};
pub use backdrop_frame::{BackdropFrame, FrameBlur, backdrop_frame, frame_alpha};
#[cfg(test)]
pub use baseline_rig::off_baseline;
pub use camera::{HudShown, MIN_WIDTH, WorldView, hud_scale, ui_scale, ui_scale_for};
pub use chrome::{action, action_no_key, back, heading, notice, strip};
pub use focus::{Stops, move_focus, walk};
pub use glass::{glass, glass_card};
pub use icon::{ICON_FONT, Icon, icon, icon_sized, icon_slot, picture};
pub use item::{entry, frame, item, item_with, link, step_button};
pub use key_line::{KeyLine, KeySlot, bound};
pub use keycap::{KeyName, KeyWords, key_face, key_words, mark, spell};
pub use keys::{HINT_GAP, HintLabel, KEY_GAP, Legend, footer, hints, key_cap, key_hint, legend};
pub use kit::button::{button, button_large, icon_button, key_button, pointer_button};
pub use kit::choice::{Choice, ChoiceOption, TabRow, choice, tabs};
pub use kit::dialog::keys as dialog_keys;
pub use kit::dialog::{Answer, Answered, Dialog, Question, dialog, dialog_open};
pub use kit::edit::{Edited, Value};
pub use kit::field::{ClearField, FieldText, TextField, search_field, text_field};
pub use kit::field_keys::{edit_text, field_focused};
pub use kit::listing::{PickRow, list_head, name_room, pick_row, pick_step, tab_pill};
pub use kit::narrow::{clipped, matches};
pub use kit::offer::{Offer, filled_offer, offers_row, spawn_offer};
pub use kit::progress::{Busy, Progress, busy, progress, sweep_offset};
pub use kit::shape::{CONTROL, CONTROL_LARGE};
pub use kit::sheet::{panel_node, sheet_title};
pub use kit::skin::Skin;
pub use kit::slider::{Slider, SliderTrack, slider};
pub use kit::stepper::{Readout, Step, Stepper, stepper};
pub use kit::surface::{BadgeTone, badge, list_row, stat_card};
pub use kit::toggle::{SwitchTrack, Toggle, toggle};
pub use line::{Line, line, spacer};
pub use list::Window;
#[cfg(test)]
pub use measure_rig::text_width;
pub use meter::{METER, STAT_LABEL, STAT_METER, Stat, meter, meter_tinted, stat, stat_in};
pub use page::{
    PAGE_FOOT, PAGE_HEAD, Page, Zone, page, page_body, page_foot, page_frame, page_head,
    page_status, page_title,
};
pub use reveal::Reveal;
pub use role::Role;
pub use rounded::{RoundedImage, inside_rounded};
pub use scroll::{BAR, Scroller, Thumb, scroll_area, scroller, thumb};
pub use section::{Section, SectionTitle, Sections, rows, section, sections};
pub use shade::hud_shadow;
pub use shade::{OverWorld, Unshaded, reach};
pub use sound::Cancels;
pub use state::{EmptyState, empty_state, notice_row};
pub use style::{
    Face, Filled, Look, Primary, Selected, Tone, ink as ink_tone, shade as text_tone, surface,
};
pub use table::{cell, head, row_with, table_head, table_row, value_cell};
pub use text::{Paint, label, text};
pub use tile::{Tile, card};
pub use toast::{Toast, Weight};
pub use tooltip::{NoTips, Tip, TipText};
pub use typing::{Entry, Typing, typing};
pub use widgets::{Overlay, caps, column, panel, root, root_on, yielding};

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use crate::settings::{Persistent, Settings};
use bevy::window::PrimaryWindow;

/// Registers the camera, the fonts, the overlays that draw above the game and the rounded cuts
/// of pictures.
fn overlay(app: &mut App) {
    let view = camera::frame_view.run_if(resized);
    app.init_resource::<UiScale>()
        .init_resource::<HudShown>()
        .add_plugins((backdrop_frame::plugin, rounded::plugin))
        .add_systems(
            Startup,
            (
                camera::spawn_camera,
                fps::spawn,
                icon::load,
                font::load,
                tooltip::spawn,
            ),
        )
        .add_systems(Update, (fps::update, camera::sync_output, tooltip::update))
        .add_systems(PostUpdate, view.before(bevy::ui::UiSystems::Prepare));
}

/// Registers the UI camera, the fonts, the backdrop, the widget looks and the interface sounds.
pub(super) fn plugin(app: &mut App) {
    overlay(app);
    app.init_resource::<Typing>()
        .add_plugins((backdrop::plugin, shade::plugin, kit::plugin))
        .add_message::<Toast>()
        .add_observer(sound::activated)
        .add_systems(
            Update,
            (
                style::focus_on_hover,
                style::update_looks,
                style::paint_texts,
                keycap::paint,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                sound::escaped,
                scroll::wheel,
                scroll::bars.run_if(any_with_component::<scroll::ScrollArea>),
                reveal::keep_in_view.run_if(any_with_component::<reveal::Reveal>),
                (sound::moved, scroll::follow_focus).run_if(resource_changed::<InputFocus>),
                (
                    keys::write.run_if(keys::stale),
                    keycap::spell.run_if(any_with_component::<KeyWords>),
                )
                    .chain(),
            ),
        );
}

/// Whether the interface must be sized again: the primary window changed, the settings did, or
/// the HUD showed or hid.
fn resized(
    windows: Query<(), (With<PrimaryWindow>, Changed<bevy::window::Window>)>,
    settings: Option<Res<Persistent<Settings>>>,
    hud: Option<Res<HudShown>>,
) -> bool {
    let changed = settings.is_some_and(|settings| settings.is_changed());
    !windows.is_empty() || changed || hud.is_some_and(|hud| hud.is_changed())
}
