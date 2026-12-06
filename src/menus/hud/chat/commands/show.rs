//! The commands that show things to look at: sample toasts, the gallery of the kit, the debug
//! overlay and a filter to look at the surface of a star through.

use bevy::prelude::*;

use crate::debug::{Overlay, ToggleOverlay};
use crate::menus::gallery::open as open_gallery;
use crate::menus::hud::toasts::dev::samples;
use crate::render::Filter;
use crate::ui::Weight;

/// The weights a sample toast can be asked by, with their names.
const WEIGHTS: [(&str, Weight); 4] = [
    ("note", Weight::Note),
    ("good", Weight::Good),
    ("warn", Weight::Warn),
    ("great", Weight::Great),
];

/// Returns the weight called `name`, whatever its case, or why there is none.
fn weight(name: &str) -> Result<Weight, String> {
    WEIGHTS
        .iter()
        .find(|(called, _)| called.eq_ignore_ascii_case(name))
        .map(|(_, weight)| *weight)
        .ok_or_else(|| format!("No toast weight {name}: note, good, warn or great."))
}

/// Writes the sample toast of the weight named first in `args`, or one of each weight.
pub fn toast(world: &mut World, args: &[&str]) -> Result<String, String> {
    let wanted = args.first().map(|name| weight(name)).transpose()?;
    let shown = samples()
        .into_iter()
        .filter(|toast| wanted.is_none_or(|wanted| toast.weight == wanted));
    let count = shown.filter_map(|toast| world.write_message(toast)).count();
    Ok(format!("Showed {count} sample toasts."))
}

/// Opens the gallery of the kit over the game. Back leads to the pause menu.
pub fn gallery(world: &mut World, _args: &[&str]) -> Result<String, String> {
    open_gallery(world);
    Ok("Opened the gallery.".to_string())
}

/// Shows or hides the debug overlay, and says which, from its state before the toggle lands.
pub fn debug(world: &mut World, _args: &[&str]) -> Result<String, String> {
    let shown = world
        .get_resource::<Overlay>()
        .is_some_and(|overlay| overlay.shown);
    world
        .write_message(ToggleOverlay)
        .ok_or_else(|| "No debug overlay in this game.".to_string())?;
    Ok(["Debug overlay on.", "Debug overlay off."][usize::from(shown)].to_string())
}

/// Puts a neutral density filter of the density given in `args` in front of the camera, 0 to take it
/// away; 5 shows the surface of a star.
pub fn filter(world: &mut World, args: &[&str]) -> Result<String, String> {
    let density = args
        .first()
        .map_or(Ok(0.0), |word| word.parse::<f32>())
        .map_err(|_| "The density is a number, such as 5.".to_string())?;
    if !(0.0..=12.0).contains(&density) {
        return Err("The density runs from 0 to 12.".to_string());
    }
    world.insert_resource(Filter { density });
    Ok(format!("Filter of density {density}."))
}
