//! What Go offers for the selected place: one button that sends the ship there and reads Stop
//! while the route to the place is flown, and one sentence that says how long the trip takes,
//! what the ship does, or why it cannot start and what to do.

use crate::computer::{
    Ask, Line, NO_PLACE, Target, arrival, card_line, pace, running, same_galaxy,
};

/// The Go button as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Button {
    /// True when the button stops the route that is flown instead of starting one.
    pub stop: bool,
    /// True when pressing the button does something.
    pub enabled: bool,
    /// True when the button flies home, through the orbital cruise.
    pub home: bool,
}

/// What the card offers: its button, if a place is shown, and its sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The button, or nothing while no place is shown.
    pub button: Option<Button>,
    /// The sentence under the button.
    pub sentence: String,
}

/// Returns what the card of the place `ask` describes offers, or how to pick a place for
/// nothing. The button stops the route while the route to the place is flown.
pub fn offer(ask: Option<&Ask>) -> Offer {
    let Some(ask) = ask else {
        let sentence = NO_PLACE.to_string();
        return Offer {
            button: None,
            sentence,
        };
    };
    let (enabled, sentence) = card_line(ask);
    let stop = ask.ours && running(ask.status);
    Offer {
        button: Some(Button {
            stop,
            enabled: enabled || stop,
            home: ask.home,
        }),
        sentence,
    }
}

/// Returns the time to get to `target`, a row of `lines`, for a ship at one of `here` flying
/// at `speed` metres per second: the trip of the warp drive, or at the speed of the ship when
/// that is faster, as in warp.
pub fn eta(
    lines: &[Line],
    here: [Option<Target>; 3],
    target: Target,
    speed: f64,
) -> Option<String> {
    let line = lines.iter().find(|line| line.target == target)?;
    let tier = pace(line.distance, same_galaxy(here, target));
    arrival(line.distance, speed.max(tier))
}
