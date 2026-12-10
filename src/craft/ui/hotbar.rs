//! The hotbar: six slots at the bottom centre of the game, black and white, the held one
//! lit and marked by the accent bar along its foot, each with its number in its top left corner,
//! the 24 pixel icon of its tool in its middle and a thin wear bar under the icon. The slots keep
//! a very light fill, so a full slot and an empty one read apart; the numbers carry the HUD shadow.
//! Right of the slots, without moving them, a held gun that can change its rounds shows that action
//! with its key: "Load fire bullets Y".

mod place;

use bevy::prelude::*;

use super::bar_view::{HudSlot, Shown};
use super::glyph::{HUD, wear_bar};
use super::here::Here;
use super::render3d::preview_badge;
use super::rounds;
use crate::craft::pack::{Pack, SLOTS};
use crate::player::Squared;
use crate::screens::{Screen, in_control};
use crate::space::on_foot;
use crate::ui::{OverWorld, Role, text, theme};

use place::{accent, corner, count};

/// Side in pixels of one slot, which is also the height of the hotbar the prompt line stands above.
pub const SIDE: f32 = 56.0;

/// Height in pixels of the accent bar that marks the held slot.
const MARK: f32 = theme::S1;

/// Width in pixels of the wear bar of a slot.
pub const BAR: f32 = 32.0;

/// Pixels between the icon of a slot and its wear bar.
pub const GAP: f32 = theme::S1;

/// Distance in pixels of the number of a slot from its top left corner.
pub const NUMBER: f32 = theme::S1;

/// Marks the row of slots.
#[derive(Component)]
pub(super) struct Hotbar;

/// Spawns the empty hotbar for the world being entered.
fn spawn(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(theme::HUD_EDGE),
        width: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        ..default()
    };
    commands.spawn((
        Hotbar,
        Shown::default(),
        OverWorld,
        DespawnOnExit(Screen::Gameplay),
        node,
        Pickable::IGNORE,
        Visibility::Hidden,
    ));
}

/// Returns one slot: number, 3D thumbnail, and wear/ammo/count indicator, marked while `held`.
fn slot(at: usize, item: Option<HudSlot>, (held, drawn): (bool, bool)) -> impl Bundle {
    let node = Node {
        width: px(SIDE),
        height: px(SIDE),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(GAP),
        ..default()
    };
    let back = match item.is_some() {
        true => theme::SLOT_FULL,
        false => theme::SLOT_EMPTY,
    };
    let ink = [theme::TEXT_2, theme::TEXT][usize::from(held && drawn)];
    let spawn = SpawnWith(move |parent: &mut ChildSpawner| {
        parent.spawn((text(format!("{}", at + 1), Role::Small, ink), corner()));
        spawn_item(parent, item);
        parent.spawn(accent(held));
    });
    (node, BackgroundColor(back), Children::spawn(spawn))
}

/// Spawns the picture of an item in a slot, with its wear, loaded rounds or count.
fn spawn_item(parent: &mut ChildSpawner, item: Option<HudSlot>) {
    match item {
        Some(HudSlot::Tool(p, worn)) => {
            parent.spawn(preview_badge(p, HUD, true));
            parent.spawn(wear_bar(BAR, worn));
        }
        Some(HudSlot::Gun(p, loaded, cap)) => {
            parent.spawn(preview_badge(p, HUD, true));
            parent.spawn((
                count(),
                text(format!("{loaded}/{cap}"), Role::Small, theme::TEXT),
            ));
        }
        Some(HudSlot::Stack(p, many)) => {
            parent.spawn(preview_badge(p, HUD, true));
            parent.spawn((count(), text(format!("{many}"), Role::Small, theme::TEXT)));
        }
        None => {}
    }
}

/// Draws the slots again when what they show changed: a picture, a count, the wear of a tool,
/// the held slot, the tool drawn or slung, or the line of the rounds of the held gun. A pack
/// marked changed with nothing new to show keeps the slots and their pictures as they are.
pub(super) fn fill(
    (pack, squared): (Res<Pack>, Res<Squared>),
    here: Here,
    mut bars: Query<(Entity, &mut Shown), With<Hotbar>>,
    mut commands: Commands,
) {
    let now = Shown::of(&pack, &here.place(), squared.drawn);
    for (bar, mut shown) in &mut bars {
        if *shown == now {
            continue;
        }
        *shown = now.clone();
        commands.entity(bar).despawn_children();
        let slots: Vec<_> = (0..SLOTS)
            .map(|at| slot(at, now.slots[at], (at == now.held, now.drawn)))
            .collect();
        commands.entity(bar).with_children(|parent| {
            for one in slots {
                parent.spawn(one);
            }
            rounds::action(parent, &pack);
        });
    }
}

/// Shows the hotbar while the player controls the robot on foot.
fn show(
    In(control): In<bool>,
    foot: Option<Res<crate::space::Location>>,
    mut bars: Query<&mut Visibility, With<Hotbar>>,
) {
    let walking = on_foot(foot);
    let wanted = match control && walking {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    for mut visibility in &mut bars {
        visibility.set_if_neq(wanted);
    }
}

/// Registers the hotbar, its number keys and the held tool.
pub(crate) fn plugin(app: &mut App) {
    let drawn = resource_changed::<Pack>
        .or_else(resource_changed::<Squared>)
        .or_else(any_match_filter::<Added<Hotbar>>);
    app.init_resource::<Squared>()
        .add_systems(OnEnter(Screen::Gameplay), spawn)
        .add_systems(
            Update,
            (
                in_control.pipe(show),
                crate::craft::wield::choose.run_if(in_control.and_then(on_foot)),
                fill.run_if(drawn),
            )
                .chain()
                .run_if(in_state(Screen::Gameplay)),
        );
}
