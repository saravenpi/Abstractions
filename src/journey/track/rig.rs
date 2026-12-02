//! Shared setup of the tracker tests: an app that holds an empty journey, the level a deed
//! reached in it, and the home planet of a universe.

use bevy::prelude::*;

use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::universe::{BodyId, Universe};

/// Returns an app with an empty journey and nothing else.
pub fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Progress>();
    app
}

/// Returns the level `deed` reached in the journey of `app`.
pub fn level(app: &App, deed: Deed) -> u32 {
    app.world().resource::<Progress>().level(deed)
}

/// Returns the home planet of universe 3.
pub fn home() -> BodyId {
    Universe::new(3).home()
}

/// Returns the first moon of the home planet of universe 3.
pub fn moon() -> BodyId {
    BodyId { moon: 1, ..home() }
}

/// Returns the planet after the home planet of universe 3, around the same star.
pub fn neighbour() -> BodyId {
    let home = home();
    BodyId {
        index: home.index + 1,
        ..home
    }
}
