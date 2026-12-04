//! The particle rule, held on the sources: in the code that throws particles, no gas, spark or drop is
//! drawn as a sphere, a box, a flat square or a cone. Gas, sparks and drops are sprites of the soft
//! sheet (`effects::Puff`, `effects::Trail`), and solids are the irregular chips of the flecks. The
//! list names every primitive mesh that is left in those folders, each with the reason it is not a
//! particle of one of the families (handoff/AUDIT-particles.md).

use std::fs;
use std::path::{Path, PathBuf};

/// The folders and files under `src` that throw particles.
const FOLDERS: [&str; 14] = [
    "effects",
    "gear/fx",
    "ship/wake",
    "ship/exhaust/dust",
    "craft/gun/flash.rs",
    "craft/gun/impact",
    "craft/gun/boom.rs",
    "craft/pack/pick",
    "avatar/puffs.rs",
    "avatar/strike/feel",
    "fauna/attack",
    "fauna/bleed",
    "render/heat",
    "world/sea",
];

/// The primitive meshes a particle must not be.
const PRIMITIVES: [&str; 8] = [
    "Rectangle::",
    "Cuboid::",
    "Sphere::",
    "Plane3d",
    "Cone::",
    "Circle::",
    "Capsule3d::",
    "RegularPolygon::",
];

/// The primitive meshes left, by the start of their path under `src` and the primitive, each with its
/// reason.
const ALLOWED: [(&str, &str, &str); 8] = [
    (
        "effects/pool.rs",
        "RegularPolygon::",
        "the diamond of a falling leaf or petal: a solid, lit and opaque",
    ),
    (
        "effects/fleck/pool.rs",
        "Sphere::",
        "the icosahedron each irregular chip is cut from, and the drop of blood stretched along its \
         flight, kept a fleck so its stain is laid where it lands",
    ),
    (
        "gear/fx/kit.rs",
        "Cone::",
        "the flame standing in the nozzle of a boot: a shaped jet fixed to the nozzle, as the \
         exhaust of a ship is",
    ),
    (
        "ship/wake/cone.rs",
        "Cone::",
        "the vapour cone of Mach 1: the shape the condensing air takes round the hull",
    ),
    (
        "fauna/attack/boss_fx/mod.rs",
        "Sphere::",
        "the glob of spit itself, a glossy ball of liquid stretched along its flight by its speed; \
         its drops, mist and trail are soft sprites",
    ),
    (
        "render/heat/sheath.rs",
        "Sphere::",
        "the bound the shader integrates the glowing shock in; no sphere is seen",
    ),
    (
        "craft/pack/pick/crack/look.rs",
        "Rectangle::",
        "the quad the crack shader draws on, laid on the struck stone or ground; no quad is seen",
    ),
    (
        "craft/pack/pick/mode/ghost.rs",
        "Cuboid::",
        "the darkened block a block dig will take: a preview of the cut, the size of the block itself",
    ),
];

/// Returns true for a file of tests, which may build any mesh.
fn tests(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let folder = path.components().any(|c| c.as_os_str() == "tests");
    folder || name.starts_with("tests") || name.ends_with("_tests.rs") || name == "rig.rs"
}

/// Pushes every Rust source under `at` to `out`, or `at` itself when it is a file.
fn sources(at: &Path, out: &mut Vec<PathBuf>) {
    if at.is_file() {
        out.push(at.to_path_buf());
        return;
    }
    let Ok(entries) = fs::read_dir(at) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") && !tests(&path) {
            out.push(path);
        }
    }
}

/// Returns the primitives `source` builds, by line, that the list does not allow for `relative`.
fn offences(relative: &str, source: &str) -> Vec<(usize, &'static str)> {
    let allowed = |primitive: &str| {
        ALLOWED
            .iter()
            .any(|(path, kind, _)| relative.starts_with(path) && *kind == primitive)
    };
    let lines = source.lines().enumerate();
    lines
        .flat_map(|(n, line)| {
            PRIMITIVES
                .iter()
                .filter(move |p| line.contains(**p))
                .map(move |p| (n + 1, *p))
        })
        .filter(|(_, primitive)| !allowed(primitive))
        .collect()
}

/// The rule tells a square card from an allowed solid.
#[test]
fn the_rule_tells_a_card_from_an_allowed_mesh() {
    let card = "let quad = meshes.add(Rectangle::new(1.0, 1.0));";
    assert_eq!(offences("gear/fx/motes.rs", card), vec![(1, "Rectangle::")]);
    let leaf = "diamond: meshes.add(RegularPolygon::new(0.5, 4)),";
    assert!(offences("effects/pool.rs", leaf).is_empty());
    assert_eq!(offences("effects/sim.rs", leaf).len(), 1);
}

/// No particle of the game is a sphere, a box, a square or a cone, outside the list.
#[test]
fn no_particle_is_a_primitive_mesh() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for folder in FOLDERS {
        sources(&root.join(folder), &mut files);
    }
    assert!(files.len() > 50, "only {} sources read", files.len());
    let mut found = Vec::new();
    for file in &files {
        let relative = file
            .strip_prefix(&root)
            .unwrap_or(file.as_path())
            .to_string_lossy()
            .replace('\\', "/");
        let source = fs::read_to_string(file).unwrap_or_default();
        for (line, primitive) in offences(&relative, &source) {
            found.push(format!("{relative}:{line} builds {primitive}"));
        }
    }
    assert!(
        found.is_empty(),
        "particles drawn as primitive meshes:\n{}",
        found.join("\n")
    );
}
