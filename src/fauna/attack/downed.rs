//! A kill confirmed: when an animal the robot wounded dies, by the blow itself or later of the blood
//! it lost, a toast names its species. An animal other animals killed has no wound of the robot and
//! is not told, and a boss has its own toast.

use bevy::prelude::*;

use super::harm::{Dead, Wounds};
use crate::fauna::beast::Beast;
use crate::screens::playing;
use crate::ui::{Icon, Toast, Weight};
use crate::world::Terrain;

/// Returns the toast for an animal of the species called `name` that the robot brought down.
pub fn words(name: &str) -> Toast {
    Toast::note(Icon::Skull, "Brought down")
        .with_detail(name)
        .weighing(Weight::Good)
}

/// Tells each animal that just died with a wound of the robot on it, by the name of its species.
pub fn downed(
    terrain: Res<Terrain>,
    fallen: Query<&Beast, (Added<Dead>, With<Wounds>)>,
    mut toasts: Option<MessageWriter<Toast>>,
) {
    let (Some(life), Some(toasts)) = (terrain.globe().life(), toasts.as_mut()) else {
        return;
    };
    for beast in &fallen {
        let species = life.species.get(usize::from(beast.index));
        if let Some(species) = species.filter(|species| !species.boss) {
            toasts.write(words(&species.name));
        }
    }
}

/// Registers the kill toast, after the harm that kills, while an animal carries a wound.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        downed
            .after(super::harm::harm)
            .run_if(any_with_component::<Wounds>.and_then(resource_exists::<Terrain>))
            .run_if(playing),
    );
}
