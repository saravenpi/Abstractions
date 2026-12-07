//! The merged shell of a cave: its main tube and side alcoves swept as smooth rings of shared vertices,
//! joined where an alcove leaves the main tube, rounded off in domes at their ends, closed at the mouth
//! by the wall ring joined to the hole in the ground, painted with the veins of its ore and carrying
//! the rocks of its kind; with the matching Avian3d trimesh collider and the sites of its minerals.

use std::collections::HashMap;
use std::iter::once;

use avian3d::prelude::*;
use bevy::prelude::*;

use super::band::add_band;
use super::branch::{Window, join};
use super::buf::ShellBuf;
use super::details::add_details;
use super::kind::CaveKind;
use super::lip::lip as fillet;
use super::minerals::{Site, sites};
use super::mouth::{Rim, throat, wall};
use super::ore::{Ores, paint};
use super::plan::CavePlan;
use super::ring::{Grain, RING_SIDES};
use super::tube::{Loop, Tube, close, quad, skin, sweep};
use super::tune::LIP_RINGS;

/// Metres above the entrance of the point every triangle of the wall of a mouth faces.
const FUNNEL: f32 = 4.0;

/// The built shell of a cave.
pub struct Shell {
    /// Its mesh, flat-shaded, with vertex colours.
    pub mesh: Mesh,
    /// Its trimesh collider.
    pub collider: Collider,
    /// Where its mineral nodes grow.
    pub sites: Vec<Site>,
}

/// The tubes of a shell, joined and closed, before the rocks of its kind are added.
pub(super) struct Body {
    /// The buffer holding them.
    pub buf: ShellBuf,
    /// How many of its first triangles are the smooth walls of its tubes and their domes: the collars
    /// of the alcoves and the mouth follow.
    #[cfg(test)]
    pub smooth: usize,
    /// Where its mineral nodes grow.
    pub sites: Vec<Site>,
}

/// Returns the linear RGBA colour of the rock of a cave of `kind` at `pos` and ring vertical factor
/// `sy`: pale limestone, black basalt, blue ice, dark wet sea rock, red sandstone or grotto slate.
pub(super) fn rock_color(kind: CaveKind, pos: Vec3, seed: u64, sy: f32) -> [f32; 4] {
    let base = match kind {
        CaveKind::Karst => [0.31, 0.29, 0.25],
        CaveKind::LavaTube => [0.09, 0.08, 0.08],
        CaveKind::Ice => [0.52, 0.64, 0.72],
        CaveKind::Sea => [0.14, 0.18, 0.18],
        CaveKind::Crevice => [0.32, 0.19, 0.13],
        CaveKind::Grotto => [0.18, 0.17, 0.23],
    };
    let wave = (pos.x * 0.37 + pos.y * 0.53 + pos.z * 0.41 + (seed % 97) as f32).sin();
    let ao = if sy < -0.2 {
        0.88
    } else {
        0.96 - sy.max(0.0) * 0.16
    };
    let tone = (ao + wave * 0.08).clamp(0.55, 1.15);
    LinearRgba::from(Color::srgb(base[0] * tone, base[1] * tone, base[2] * tone)).to_f32_array()
}

/// Closes the mouth of `plan`: the wall ring from the `rim` of the hole in the ground down to the
/// throat, the rounded lip turning down from it ring by ring, see [`fillet`], and the band of the
/// ramp, walls and brow from the last ring of the lip to `first`, the first ring of the tunnel, see
/// [`add_band`].
/// Every edge of the wall is shared with the ground at the rim, with the wall itself or with the
/// tunnel at the throat, so nothing under the ground shows through the mouth. The wall welds the
/// ends its triangles share.
fn close_mouth(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim, first: &Loop) {
    if rim.edges.is_empty() {
        return;
    }
    let lip = throat(rim, plan.forward(), plan.hole());
    let over = Vec3::Y * (plan.entry_y + FUNNEL);
    let mut welded: HashMap<[u32; 3], u32> = HashMap::new();
    let mut weld = |buf: &mut ShellBuf, p: Vec3| {
        let key = p.to_array().map(f32::to_bits);
        *welded
            .entry(key)
            .or_insert_with(|| buf.vertex(p, rock_color(plan.kind, p, plan.seed, 0.2)))
    };
    let mut ring: Loop = lip.map(|p| weld(buf, p));
    for [a, b, c] in wall(rim, &lip, plan.forward()) {
        let tri = [a, b, c].map(|p| weld(buf, p));
        buf.tri(tri, over - (a + b + c) / 3.0);
    }
    for k in 2..=LIP_RINGS {
        let next: Loop = fillet(rim, plan.forward(), plan.hole(), k).map(|p| weld(buf, p));
        for s in 0..RING_SIDES {
            let t = (s + 1) % RING_SIDES;
            quad(buf, [ring[s], ring[t], next[s], next[t]], Some(over));
        }
        ring = next;
    }
    add_band(buf, plan, rim, (&ring, first));
}

/// The tubes of a cave swept and joined: its main tube and its alcoves, skinned with the windows the
/// alcoves open in the main tube, rounded off in domes, and the collars joining them.
pub(super) struct Tubes {
    /// The buffer holding them.
    pub buf: ShellBuf,
    /// The main tube.
    main: Tube,
    /// Each alcove and the window it opens in the main tube.
    alcoves: Vec<(Tube, Window)>,
    /// How many of the first triangles are the smooth walls of the tubes and their domes.
    #[cfg(test)]
    smooth: usize,
}

/// Returns the tubes of `plan`: the main tube and its alcoves, each skinned and closed in a dome, and
/// the collars that open the main tube into its alcoves.
pub(super) fn tubes(plan: &CavePlan) -> Tubes {
    let grain = Grain::new(plan.kind, plan.seed);
    let cave = (&grain, plan.seed);
    let mut buf = ShellBuf::default();
    let main = sweep(&mut buf, &plan.main_spine, cave);
    let alcoves: Vec<(Tube, Window)> = plan
        .alcoves
        .iter()
        .map(|alcove| (sweep(&mut buf, &alcove.spine, cave), Window::of(alcove)))
        .collect();
    skin(&mut buf, &main, &|i, s| {
        alcoves.iter().any(|(_, w)| w.holds(i, s))
    });
    close(&mut buf, &main, cave);
    for (tube, _) in &alcoves {
        skin(&mut buf, tube, &|_, _| false);
        close(&mut buf, tube, cave);
    }
    #[cfg(test)]
    let smooth = buf.triangles().len();
    for (tube, window) in &alcoves {
        join(&mut buf, &main, tube, *window);
    }
    Tubes {
        buf,
        main,
        alcoves,
        #[cfg(test)]
        smooth,
    }
}

/// Builds the tubes of the shell of `plan` and the mouth joined to `rim`; then paints the veins of
/// `ores` and finds the sites of its minerals, seated on the rock.
pub(super) fn body(plan: &CavePlan, rim: &Rim, ores: &Ores) -> Body {
    let Tubes {
        mut buf,
        main,
        alcoves,
        #[cfg(test)]
        smooth,
    } = tubes(plan);
    if let Some(first) = main.rings.first() {
        close_mouth(&mut buf, plan, rim, first);
    }
    let open = |i: usize, s: usize| alcoves.iter().any(|(_, w)| w.holds(i, s));
    let tubes: Vec<&Tube> = once(&main).chain(alcoves.iter().map(|(t, _)| t)).collect();
    paint(&mut buf, &tubes, ores);
    let sites = sites(&buf, &tubes, (ores, plan), &open);
    Body {
        buf,
        #[cfg(test)]
        smooth,
        sites,
    }
}

/// Builds ONE merged cave shell mesh, flat-shaded with inward normals and vertex colours, its trimesh
/// collider and the sites of its minerals, joined to the ground along `rim`, the rim of the hole its
/// mouth cuts, its veins from `ores`.
pub fn build_cave_shell(plan: &CavePlan, rim: &Rim, ores: &Ores) -> Shell {
    let Body { mut buf, sites, .. } = body(plan, rim, ores);
    add_details(&mut buf, plan, rim);
    let (mesh, collider) = buf.finish();
    Shell {
        mesh,
        collider,
        sites,
    }
}
