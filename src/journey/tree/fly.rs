//! The fly branch: the wingsuit, the map, the ship, orbit and the worlds past it, each class of
//! ground, the air of a gas giant and another galaxy.

use super::super::deed::Deed;
use super::super::node::{Branch, Node};
use super::ROOT;
use crate::ui::Icon;

/// The branch of every node of this file.
const B: Branch = Branch::Fly;

/// The fly branch, each node after its parent.
pub const NODES: [Node; 23] = [
    Node::new(
        B,
        ["map", "Chart room", "Open the map."],
        Icon::Map,
        &[ROOT],
        (Deed::Map, 1),
    ),
    Node::new(
        B,
        ["pin", "Marked", "Drop a pin where you stand."],
        Icon::MapPin,
        &["map"],
        (Deed::Pin, 1),
    ),
    Node::new(
        B,
        [
            "course",
            "Autopilot",
            "Set a course on the map and let the ship fly it.",
        ],
        Icon::Go,
        &["map"],
        (Deed::Course, 1),
    ),
    Node::new(
        B,
        ["wings", "Wings out", "Spread your wingsuit in the air."],
        Icon::Air,
        &[ROOT],
        (Deed::Wings, 1),
    ),
    Node::new(
        B,
        ["board", "Pilot's seat", "Board your ship."],
        Icon::ShipParked,
        &["wings"],
        (Deed::Boarded, 1),
    ),
    Node::new(
        B,
        ["liftoff", "Wheels up", "Lift the ship off the ground."],
        Icon::GearUp,
        &["board"],
        (Deed::Liftoff, 1),
    ),
    Node::new(
        B,
        [
            "soft_landing",
            "Soft touch",
            "Land the ship without hurting it.",
        ],
        Icon::GearDown,
        &["liftoff"],
        (Deed::SoftLanding, 1),
    ),
    Node::new(
        B,
        [
            "space",
            "Above the air",
            "Fly the ship above the air of a planet.",
        ],
        Icon::Altitude,
        &["liftoff"],
        (Deed::Space, 1),
    ),
    Node::new(
        B,
        ["orbit", "Orbit", "Fly a closed path around a planet."],
        Icon::Orbit,
        &["space"],
        (Deed::Orbit, 1),
    ),
    Node::new(
        B,
        [
            "homecoming",
            "Homecoming",
            "Come back from space and land on your home planet.",
        ],
        Icon::ShipFlying,
        &["orbit"],
        (Deed::Returned, 1),
    ),
    Node::new(
        B,
        [
            "offworld",
            "Off-world",
            "Walk on a world that is not your home, a planet or a moon.",
        ],
        Icon::Planet,
        &["orbit"],
        (Deed::Worlds, 2),
    ),
    Node::new(
        B,
        ["moon", "Moonwalk", "Walk on a moon."],
        Icon::Moon,
        &["orbit"],
        (Deed::Moon, 1),
    ),
    Node::new(
        B,
        ["planet2", "Another world", "Walk on another planet."],
        Icon::Planet,
        &["orbit"],
        (Deed::Planet, 1),
    ),
    Node::new(
        B,
        ["five_worlds", "Wanderer", "Walk on five worlds."],
        Icon::Compass,
        &["planet2"],
        (Deed::Worlds, 5),
    ),
    Node::new(
        B,
        ["warp", "Warp", "Engage the warp drive."],
        Icon::ShipWarp,
        &["orbit"],
        (Deed::Warp, 1),
    ),
    Node::new(
        B,
        ["star2", "Another sun", "Fly into another star system."],
        Icon::Star,
        &["warp"],
        (Deed::Star, 1),
    ),
    Node::new(
        B,
        ["desert", "Dune walker", "Walk on a desert world."],
        Icon::Dust,
        &["offworld"],
        (Deed::Desert, 1),
    ),
    Node::new(
        B,
        ["ice", "Cold feet", "Walk on an ice world."],
        Icon::Snow,
        &["offworld"],
        (Deed::Ice, 1),
    ),
    Node::new(
        B,
        ["barren", "Bare rock", "Walk on a barren world."],
        Icon::Terrain,
        &["offworld"],
        (Deed::Barren, 1),
    ),
    Node::new(
        B,
        ["lava", "Hot ground", "Walk on a lava world."],
        Icon::Temperature,
        &["offworld"],
        (Deed::Lava, 1),
    ),
    Node::new(
        B,
        [
            "far_shore",
            "Far shore",
            "Walk on an ocean or island world that is not your home.",
        ],
        Icon::Water,
        &["offworld"],
        (Deed::Shore, 1),
    ),
    Node::new(
        B,
        [
            "giant",
            "Cloud skimmer",
            "Fly the ship through the air of a gas giant.",
        ],
        Icon::Cloudy,
        &["space"],
        (Deed::Giant, 1),
    ),
    Node::new(
        B,
        ["galaxy2", "Far galaxy", "Fly into another galaxy."],
        Icon::Galaxy,
        &["star2"],
        (Deed::Galaxy, 1),
    ),
];
