//! Editing and display of the settings of a fight and of what it shows: the difficulty, the screen
//! shake, the flashes, the outline of the aimed thing and the hit indicators.

use super::field::Field;
use crate::settings::Gameplay;

/// Steps a fight setting by `dir`, each on its own steps. Any other field is left alone.
pub fn step(play: &mut Gameplay, field: Field, dir: i32) {
    match field {
        Field::Combat => play.combat = play.combat.moved(dir),
        Field::ScreenShake => play.shake = play.shake.moved(dir),
        Field::Flashes => play.flashes = play.flashes.moved(dir),
        Field::Outline => play.outline = play.outline.moved(dir),
        Field::HitIndicators => play.hit_indicators = play.hit_indicators.moved(dir),
        _ => {}
    }
}

/// Returns the value of a fight setting as the settings show it, or nothing for another field.
pub fn display(play: &Gameplay, field: Field) -> Option<&'static str> {
    match field {
        Field::Combat => Some(play.combat.label()),
        Field::ScreenShake => Some(play.shake.label()),
        Field::Flashes => Some(play.flashes.label()),
        Field::Outline => Some(play.outline.label()),
        Field::HitIndicators => Some(play.hit_indicators.label()),
        _ => None,
    }
}
