//! Toasts for what happens to the journey, the robot and the ship: a course set and reached, the
//! game saved, a part of the robot broken and a landing that damaged the ship. Each system reads a
//! signal its area already gives.

use bevy::prelude::*;

use super::feed::{Heard, broken};
use crate::computer::{Destination, Engage, RouteStatus};
use crate::condition::{Condition, Part};
use crate::saves::SavedFlash;
use crate::ship::ShipEvent;
use crate::ui::{Icon, Toast, Weight};
use crate::universe::Universe;

/// Tells the course the player just handed to the autopilot.
pub fn engaged(
    event: On<Engage>,
    universe: Option<Res<Universe>>,
    mut toasts: MessageWriter<Toast>,
) {
    if let Some(universe) = universe {
        let name = event.0.name(&universe);
        toasts.write(Toast::note(Icon::Route, format!("Course set: {name}")));
    }
}

/// Tells that the ship arrived where the course led, once per arrival.
pub fn arrived(
    status: Res<RouteStatus>,
    destination: Res<Destination>,
    universe: Option<Res<Universe>>,
    mut toasts: MessageWriter<Toast>,
) {
    let (Some(target), Some(universe)) = (destination.0, universe) else {
        return;
    };
    if *status == RouteStatus::Arrived {
        let words = format!("Arrived at {}", target.name(&universe));
        toasts.write(Toast::note(Icon::Route, words).weighing(Weight::Good));
    }
}

/// Tells that the game was saved, once per save.
pub fn saved(flash: Res<SavedFlash>, mut heard: ResMut<Heard>, mut toasts: MessageWriter<Toast>) {
    let showing = flash.0 > 0.0;
    if showing && !heard.saved {
        toasts.write(Toast::note(Icon::Check, "Game saved"));
    }
    heard.saved = showing;
}

/// Tells each part of the robot that just broke, and where to mend it.
pub fn hurt(condition: Res<Condition>, mut heard: ResMut<Heard>, mut toasts: MessageWriter<Toast>) {
    let now = broken(&condition);
    let before = heard.broken.replace(now).unwrap_or(now);
    for (part, _) in Part::ALL
        .into_iter()
        .zip(now.into_iter().zip(before))
        .filter(|(_, (now, before))| *now && !*before)
    {
        let toast = Toast::note(Icon::Danger, format!("{} broken", part.name()));
        let toast = toast.with_detail("Mend it at the home base");
        toasts.write(toast.weighing(Weight::Warn));
    }
}

/// Tells a landing that damaged the ship, with what is left of its frame.
pub fn landed(
    mut events: MessageReader<ShipEvent>,
    mut heard: ResMut<Heard>,
    mut toasts: MessageWriter<Toast>,
) {
    for event in events.read() {
        let ShipEvent::Touchdown { damage, .. } = *event else {
            continue;
        };
        let before = heard.damage.replace(damage).unwrap_or(damage);
        if damage > before {
            let left = ((1.0 - damage) * 100.0).round().max(0.0);
            let toast = Toast::note(Icon::ShipDamaged, "Hard landing");
            let toast = toast.with_detail(format!("Ship frame at {left} %"));
            toasts.write(toast.weighing(Weight::Warn));
        }
    }
}
