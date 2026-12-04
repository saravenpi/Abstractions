//! The Pack, Craft and Recipes tabs on a staged pack, the rest of the HUD hidden under the
//! screen: the Pack tab empty, then with stones and a hide and the icon of each material; Tab to
//! the Craft tab, "by hand" beside its name, its recipes under All, Craftable, Basics and Weapons,
//! the first recipe that can be made chosen and made, a tool going into the hotbar slot with the
//! icon of its recipe; Tab to the Recipes guide, its rows naming where each recipe is made and no Make button;
//! Tab back to the Pack tab with the tool in its row; then the hotbar of the game with that icon
//! once the screen is closed: shots `f0` to `f9`.

use abstractions::craft::Pack;
use abstractions::craft::matter::{Class, Grade, Mineral, Stuff, Treatments, WoodKind};
use abstractions::craft::pack::Stack;
use abstractions::craft::ui::{Bench, Workshop};

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "workshop";

/// Returns `mass` kilograms of `mineral`.
fn stone(mineral: Mineral, mass: f32) -> Stack {
    Stack {
        stuff: Stuff::Mineral(mineral),
        material: mineral.material(),
        mass,
    }
}

/// Returns `mass` kilograms of a clean tissue of `class` from the first species of the planet of
/// terrain seed `planet`, so the pack names it after that species.
fn tissue(planet: u64, class: Class, mass: f32) -> Stack {
    Stack {
        stuff: Stuff::Tissue {
            planet,
            species: 0,
            tissue: 0,
            class,
            grade: Grade::Clean,
            treated: Treatments::default(),
        },
        material: class.anchor(),
        mass,
    }
}

/// Puts `stacks` in the pack.
fn stow(world: &mut World, stacks: &[Stack]) {
    let mut pack = world.resource_mut::<Pack>();
    for stack in stacks {
        pack.stow(*stack, f32::INFINITY);
    }
}

/// Says what the screen shows and shoots it as `name`.
fn shoot(world: &mut World, name: &str) {
    say(
        STAGE,
        &format!("{name}: {}; {}", pack_words(world), offer_words(world)),
    );
    shot(world, name);
}

/// Empties the pack, marked kitted so the starting kit does not fill it again, and the bench, and
/// opens the screen on `pack_key`.
fn start(world: &mut World, pack_key: KeyCode, frame: u32) {
    if frame == 1 {
        tidy(world);
        view(world, ViewMode::First, ViewMode::First);
        *world.resource_mut::<Pack>() = Pack {
            kitted: true,
            ..Pack::default()
        };
        *world.resource_mut::<Bench>() = Bench::default();
    }
    tap(world, pack_key, frame, 10);
}

/// Puts six sticks in the pack, the shaft of a stone pickaxe.
fn sticks(world: &mut World) {
    let stick = WoodKind::Stick;
    let mut pack = world.resource_mut::<Pack>();
    pack.add_stack(Stuff::Wood(stick), stick.material(), 6);
}

/// Each category in turn with the Right arrow, from All: shots `f2` to `f5`.
fn categories(world: &mut World, frame: u32) {
    let names = [
        "f2-craft-all",
        "f3-craft-craftable",
        "f4-craft-basics",
        "f5-craft-weapons",
    ];
    let at = ((frame - 120) / 30) as usize;
    if (frame - 120).is_multiple_of(30) {
        shoot(world, names[at]);
    }
    if at < 3 {
        tap(world, KeyCode::ArrowRight, frame, 121 + 30 * at as u32);
    }
}

/// The staged pack on the screen, step by step: empty, stones and a hide, then bone, wood and
/// sticks, each category, back to Craftable with its first recipe chosen and made, and the hotbar
/// of the game.
pub fn play_workshop(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let pack_key = bound(world, |s| s.controls.keys.pack);
    start(world, pack_key, frame);
    let open = *world.resource::<State<Workshop>>().get() == Workshop::Open;
    let planet = world.resource::<Terrain>().seed();
    match frame {
        50 if !open => return gave_up(world, STAGE, "the pack key did not open the pack"),
        50 => shoot(world, "f0-pack-empty"),
        55 => stow(
            world,
            &[
                stone(Mineral::Flint, 1.5),
                stone(Mineral::Basalt, 2.0),
                tissue(planet, Class::Hide, 1.0),
            ],
        ),
        80 => shoot(world, "f1-pack-stones-hide"),
        85 => stow(
            world,
            &[
                tissue(planet, Class::Bone, 2.0),
                tissue(planet, Class::Wood, 3.0),
            ],
        ),
        86 => sticks(world),
        90..=91 => tap(world, KeyCode::Tab, frame, 90),
        120..=210 => categories(world, frame),
        211..=216 => [211, 214]
            .into_iter()
            .for_each(|at| tap(world, KeyCode::ArrowLeft, frame, at)),
        240 => shoot(world, "f6-recipe-chosen"),
        241..=242 => tap(world, KeyCode::Enter, frame, 241),
        270 => shoot(world, "f7-made"),
        271..=272 => tap(world, KeyCode::Tab, frame, 271),
        285 => shoot(world, "f8-recipes-guide"),
        286..=287 => tap(world, KeyCode::Tab, frame, 286),
        300 => shoot(world, "f8-pack-made"),
        301..=302 => tap(world, pack_key, frame, 301),
        340 => shoot(world, "f9-hud-hotbar"),
        360 => return Act::Next,
        _ => {}
    }
    Act::Wait
}
