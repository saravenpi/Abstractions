//! The held flashlight in the hand: its light stands at the robot's right hand and points where
//! the camera looks. In first person the hand is low and right before the eye, as a gun at the
//! hip; in third person the light leaves the lens ahead of the posed wrist.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::AvatarSet;
use super::animate::Anim;
use super::lamp::{casts, changed};
use super::own::Own;
use super::rig::{Seg, globals};
use super::show::Shown;
use super::tune::{TORCH_HAND, TORCH_LENS};
use crate::craft::flashlight::Flashlight;
use crate::render::{GameCamera, Shelter};
use crate::settings::{Persistent, Settings};

/// The camera, with the entity it hangs from.
type Cameras<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, Option<&'static ChildOf>),
    (With<GameCamera>, Without<Flashlight>),
>;

/// The posed bodies, with the entity each hangs from.
type Bodies<'w, 's> = Query<
    'w,
    's,
    (&'static Anim, &'static Transform, Option<&'static ChildOf>),
    Without<Flashlight>,
>;

/// What the light is placed from: the body of this machine, the camera and the view.
#[derive(SystemParam)]
pub struct Hold<'w, 's> {
    /// Finds the body of the player at this machine.
    own: Own<'w, 's>,
    /// How much of the body is drawn: first or third person.
    shown: Option<Res<'w, Shown>>,
    /// The game camera.
    cameras: Cameras<'w, 's>,
    /// The bodies.
    bodies: Bodies<'w, 's>,
    /// The transforms of the entities the camera and the bodies hang from.
    parents: Query<'w, 's, &'static Transform, Without<Flashlight>>,
}

impl Hold<'_, '_> {
    /// Returns the transform of `local` in the frame its parent `of` hangs in, one level up.
    fn world(&self, local: &Transform, of: Option<&ChildOf>) -> Transform {
        let base = of.and_then(|of| self.parents.get(of.parent()).ok());
        base.copied().unwrap_or(Transform::IDENTITY) * *local
    }

    /// Returns where the light of the flashlight stands and looks this frame, or nothing without a
    /// camera.
    fn light(&self) -> Option<Transform> {
        let (camera, of) = self.cameras.single().ok()?;
        let eye = self.world(camera, of);
        let (look, up) = (eye.forward(), eye.up());
        let first = self
            .shown
            .as_deref()
            .is_none_or(|shown| *shown != Shown::Full);
        let wrist = self
            .own
            .body()
            .and_then(|(_, body)| self.bodies.get(body).ok());
        let at = match (first, wrist) {
            (false, Some((anim, body, of))) => {
                let hand = globals(&anim.pose)[Seg::HandR as usize].translation;
                self.world(body, of).transform_point(hand) + look * TORCH_LENS
            }
            _ => eye.transform_point(Vec3::from_array(TORCH_HAND)),
        };
        Some(Transform::from_translation(at).looking_to(look, up))
    }
}

/// Puts the light of the flashlight in the hand, along the aim.
pub fn aim(hold: Hold, mut lights: Query<&mut Transform, With<Flashlight>>) {
    let Some(placed) = hold.light() else {
        return;
    };
    for mut light in &mut lights {
        *light = placed;
    }
}

/// Lets the flashlight cast shadows under the rule of the own lamp: under rock whenever the sun
/// casts them, in the open when the lighting setting allows it. A world without settings casts
/// none.
pub fn shadows(
    settings: Option<Res<Persistent<Settings>>>,
    shelter: Option<Res<Shelter>>,
    mut lights: Query<&mut SpotLight, With<Flashlight>>,
) {
    let Some(settings) = settings else {
        return;
    };
    let open = shelter.map_or(1.0, |shelter| shelter.0);
    for mut light in &mut lights {
        let wanted = casts(&settings.graphics, open, light.shadow_maps_enabled);
        if light.shadow_maps_enabled != wanted {
            light.shadow_maps_enabled = wanted;
        }
    }
}

/// Registers the light of the flashlight in the hand, placed once the body is posed, and its
/// shadows.
pub(super) fn plugin(app: &mut App) {
    let fresh = any_match_filter::<Added<Flashlight>>;
    app.add_systems(
        Update,
        (
            aim.after(AvatarSet::Animate)
                .run_if(any_with_component::<Flashlight>),
            shadows.run_if(fresh.or_else(changed)),
        ),
    );
}
