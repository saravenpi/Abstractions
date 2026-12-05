//! Toasts for what happens to the journey, the robot, its tools and the ship: a course set and
//! reached, a part of the robot broken, an edge gone dull and a landing that damaged the ship. Each
//! system reads a signal its area already gives.

use bevy::prelude::*;

use super::feed::{Heard, broken};
use crate::computer::{Destination, Engage, RouteStatus};
use crate::condition::{Condition, Part};
use crate::craft::Pack;
use crate::craft::build::Place;
use crate::craft::ui::here::Here;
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
        let toast = toast.with_detail("Repair it at the repair station of the home base");
        toasts.write(toast.weighing(Weight::Warn));
    }
}

/// Returns the ids of the tools of `pack` whose edge is dull at `place`.
pub fn dull(pack: &Pack, place: &Place) -> Vec<u32> {
    let worn = pack.items.iter().filter(|item| item.dull(place));
    worn.map(|item| item.id).collect()
}

/// Tells that an edge just went dull, and where to dress it: once, however many did at once. A
/// dull tool that is out of the pack, a thrown javelin, is remembered, so taking it back is no
/// news. The tools that are dull when the world is entered are no news either.
pub fn dulled(
    pack: Res<Pack>,
    here: Here,
    mut heard: ResMut<Heard>,
    mut toasts: MessageWriter<Toast>,
) {
    let now = dull(&pack, &here.place());
    let before = heard.dull.take().unwrap_or_else(|| now.clone());
    if now.iter().any(|id| !before.contains(id)) {
        let toast = Toast::note(Icon::Repair, "Edge dull");
        let toast = toast.with_detail("Dress it at a workbench");
        toasts.write(toast.weighing(Weight::Warn));
    }
    let away = before.into_iter().filter(|id| pack.item(*id).is_none());
    heard.dull = Some(away.chain(now).collect());
}

/// Tells a landing that damaged the ship. It gives no number: nothing reads or repairs the
/// frame of the ship.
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
            let toast = Toast::note(Icon::ShipDamaged, "Hard landing");
            toasts.write(toast.weighing(Weight::Warn));
        }
    }
}
