//! Shared UI camera, theme, fonts, icons, backdrop and widgets.

mod backdrop;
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
mod keys;
#[cfg(test)]
mod keys_tests;
mod kit;
mod list;
#[cfg(test)]
mod measure_rig;
mod meter;
pub mod motion;
mod page;
mod reveal;
#[cfg(test)]
mod rules_tests;
mod scroll;
mod section;
mod shade;
#[cfg(test)]
mod shade_tests;
pub mod sign;
mod sound;
mod state;
mod style;
mod table;
#[cfg(test)]
mod tests_panel;
#[cfg(test)]
mod tests_tone;
pub mod theme;
#[cfg(test)]
mod theme_tests;
mod tile;
mod toast;
mod tooltip;
pub mod units;
mod widgets;

pub use backdrop::{Backdrop, Blurred, backdrop_luminance, contrast, warm_up};
#[cfg(test)]
pub use baseline_rig::off_baseline;
pub use camera::{MIN_WIDTH, WorldView, ui_scale, ui_scale_for};
pub use chrome::{action, back, heading, notice, strip};
pub use focus::{Stops, move_focus, walk};
pub use glass::{glass, glass_card};
pub use icon::{ICON_FONT, ICONS_VERSION, Icon, icon, icon_sized, icon_slot};
pub use item::{entry, frame, item, item_with, label, link, step_button};
pub use key_line::{KeyLine, KeySlot, bound, key_label, key_text};
pub use keys::{
    HINT_GAP, HintLabel, KEY_GAP, KeyName, Legend, footer, hints, key_cap, key_hint, legend,
};
pub use kit::button::{button, button_large, icon_button, key_button};
pub use kit::choice::{Choice, ChoiceMark, ChoiceOption, TabRow, choice, tabs};
pub use kit::dialog::keys as dialog_keys;
pub use kit::dialog::{Answer, Answered, DIALOG_GROUP, Dialog, Question, dialog, dialog_open};
pub use kit::edit::{Edited, Value};
pub use kit::field::{ClearField, FieldText, TextField, search_field, text_field};
pub use kit::field_keys::{edit_text, field_focused};
pub use kit::progress::{Busy, Progress, ProgressFill, busy, progress, sweep_offset};
pub use kit::shape::{CONTROL, CONTROL_LARGE};
pub use kit::skin::Skin;
pub use kit::slider::{Slider, SliderTrack, slider};
pub use kit::stepper::{Readout, Step, Stepper, stepper};
pub use kit::surface::{BadgeTone, badge, list_row, stat_card};
pub use kit::toggle::{SwitchKnob, SwitchTrack, Toggle, toggle};
pub use list::Window;
#[cfg(test)]
pub use measure_rig::text_width;
pub use meter::{METER, STAT_LABEL, STAT_METER, Stat, meter, stat};
pub use page::{
    PAGE_FOOT, PAGE_HEAD, Page, Zone, page, page_body, page_foot, page_frame, page_head,
    page_status, page_title,
};
pub use reveal::Reveal;
pub use scroll::{BAR, BAR_GAP, ScrollArea, Scroller, Thumb, scroll_area, scroller, thumb};
pub use section::{
    Section, SectionTitle, Sections, groups, rows, section, section_title, sections,
};
pub use shade::hud_shadow;
pub use shade::{OverWorld, Unshaded, reach};
pub use sound::Cancels;
pub use state::{EmptyState, NoticeRow, empty_state, notice_row};
pub use style::{
    Face, Filled, Look, Primary, Selected, Tone, ink as ink_tone, shade as text_tone, surface,
};
pub use table::{cell, head, row_with, table_head, table_row, value_cell};
pub use tile::{TallRow, Tile, card, lifted, line, row_tall, words};
pub use toast::{Toast, Weight};
pub use tooltip::{Tip, TipText};
pub use widgets::{Overlay, caps, column, panel, root, root_on, rule, text, yielding};

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use crate::settings::{Persistent, Settings};
use bevy::window::PrimaryWindow;

/// Registers the camera, the fonts and the overlays that draw above the game.
fn overlay(app: &mut App) {
    app.init_resource::<UiScale>()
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
        .add_systems(Update, camera::frame_view.run_if(resized));
}

/// Registers the UI camera, the fonts, the backdrop, the widget looks and the interface sounds.
pub(super) fn plugin(app: &mut App) {
    overlay(app);
    app.add_plugins((backdrop::plugin, shade::plugin, kit::plugin))
        .add_message::<Toast>()
        .add_observer(sound::activated)
        .add_systems(
            Update,
            (
                style::focus_on_hover,
                style::update_looks,
                style::paint_texts,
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
                keys::write.run_if(keys::stale),
            ),
        );
}

/// Whether the interface must be sized again: the primary window changed, or the settings did.
fn resized(
    windows: Query<(), (With<PrimaryWindow>, Changed<bevy::window::Window>)>,
    settings: Option<Res<Persistent<Settings>>>,
) -> bool {
    !windows.is_empty() || settings.is_some_and(|settings| settings.is_changed())
}
