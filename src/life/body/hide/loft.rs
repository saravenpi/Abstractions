//! The lofted trunk of a hide: the stations of a `Loft` in metres in the frame of the torso, joined
//! along its length, with its signed distance and the box it fills.
//!
//! The values of the stations are joined by monotone cubic curves (Fritsch and Butland 1984), so a
//! section between two stations never grows past either of them and the back line never wobbles. A
//! section is two half ellipses that share their widest line, a tall one over a short one for a chest.
//! Each end is closed by half an ellipsoid whose base is the end section, out to the end of the plain
//! torso; the end stations are level, so the cap leaves the trunk without a crease.
//!
//! The distance is the ellipsoid bound of `solid` taken in the plane of the section: exact on the
//! surface, and a little long where the section changes fast along the body.

use bevy::math::{Vec3, Vec4};

use super::solid::ellipsoid;
use super::tune::WIDEST;
use crate::life::body::Loft;

/// One station in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    /// Where it stands along Z of the torso frame, metres.
    z: f32,
    /// Its half width, back line and belly line in metres, and where it is widest from 0 to 1.
    values: [f32; 4],
}

/// A loft placed on its torso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lofted {
    /// The stations from the head end to the tail end; only the first `count` are set.
    rows: [Row; Loft::MOST],
    /// How many stations it has.
    count: usize,
    /// Length of the cap at the head end and at the tail end, metres.
    caps: [f32; 2],
    /// Smallest radius of a section, metres.
    thin: f32,
}

impl Lofted {
    /// Returns `loft` on a torso of half extents `half` metres, no thinner than `thin` metres in
    /// radius, or nothing when it has fewer than two stations, more than [`Loft::MOST`], or stations
    /// out of order.
    pub fn of(loft: &Loft, half: Vec3, thin: f32) -> Option<Self> {
        let count = loft.stations.len();
        if !(2..=Loft::MOST).contains(&count) {
            return None;
        }
        let empty = Row {
            z: 0.0,
            values: [0.0; 4],
        };
        let mut rows = [empty; Loft::MOST];
        for (row, s) in rows.iter_mut().zip(&loft.stations) {
            let girth = s.girth.clamp(WIDEST.0, WIDEST.1);
            row.z = s.along.clamp(-1.0, 1.0) * half.z;
            row.values = [s.wide * half.x, s.top * half.y, s.bottom * half.y, girth];
        }
        let ordered = rows[..count].windows(2).all(|w| w[0].z < w[1].z);
        let caps = [rows[0].z + half.z, half.z - rows[count - 1].z].map(|c| c.max(thin));
        ordered.then_some(Self {
            rows,
            count,
            caps,
            thin,
        })
    }

    /// Returns the slope along Z of the values of station `i`: level at both ends and wherever a value
    /// turns, the harmonic mean of the slopes on its two sides elsewhere, which keeps the curve
    /// between two stations within their values.
    fn slope(&self, i: usize) -> Vec4 {
        if i == 0 || i + 1 >= self.count {
            return Vec4::ZERO;
        }
        let [a, b, c] = [self.rows[i - 1], self.rows[i], self.rows[i + 1]];
        let [before, here, after] = [a.values, b.values, c.values].map(Vec4::from_array);
        let (rise, fall) = ((here - before) / (b.z - a.z), (after - here) / (c.z - b.z));
        let mean = 2.0 * rise * fall / (rise + fall);
        Vec4::select((rise * fall).cmpgt(Vec4::ZERO), mean, Vec4::ZERO)
    }

    /// Returns the section at `z` along the torso, or the nearest end section past an end: its half
    /// width, the height of its widest line, and its half heights over and under that line, metres.
    fn section(&self, z: f32) -> Vec4 {
        let rows = &self.rows[..self.count];
        let ahead = rows[1..].iter().position(|r| z < r.z);
        let i = ahead.unwrap_or(self.count - 2).min(self.count - 2);
        let (a, b) = (rows[i], rows[i + 1]);
        let span = b.z - a.z;
        let t = ((z - a.z) / span).clamp(0.0, 1.0);
        let (t2, t3) = (t * t, t * t * t);
        let v = Vec4::from_array(a.values) * (2.0 * t3 - 3.0 * t2 + 1.0)
            + self.slope(i) * (span * (t3 - 2.0 * t2 + t))
            + Vec4::from_array(b.values) * (3.0 * t2 - 2.0 * t3)
            + self.slope(i + 1) * (span * (t3 - t2));
        let tall = (v.y - v.z).max(self.thin / WIDEST.0);
        let low = 0.5 * (v.y + v.z - tall);
        Vec4::new(
            v.x.max(self.thin),
            low + tall * v.w,
            tall * (1.0 - v.w),
            tall * v.w,
        )
    }

    /// Returns the signed distance in metres from `q`, in the frame of the torso, to the surface of the
    /// loft: negative inside.
    pub fn distance(&self, q: Vec3) -> f32 {
        let (first, last) = (self.rows[0].z, self.rows[self.count - 1].z);
        let (past, long) = match q.z {
            z if z < first => (z - first, self.caps[0]),
            z if z > last => (z - last, self.caps[1]),
            _ => (0.0, f32::INFINITY),
        };
        let s = self.section(q.z);
        let tall = if q.y < s.y { s.w } else { s.z };
        ellipsoid(Vec3::new(q.x, q.y - s.y, past), Vec3::new(s.x, tall, long))
    }

    /// Returns the lowest and highest corners of the box the loft fills in the frame of the torso.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let rows = &self.rows[..self.count];
        let most = |value: usize, sign: f32| {
            let values = rows.iter().map(|r| sign * r.values[value]);
            values.fold(f32::MIN, f32::max)
        };
        let slack = self.thin / WIDEST.0;
        let wide = most(0, 1.0).max(self.thin);
        let low = Vec3::new(-wide, -most(2, -1.0) - slack, rows[0].z - self.caps[0]);
        let end = rows[self.count - 1].z + self.caps[1];
        (low, Vec3::new(wide, most(1, 1.0) + slack, end))
    }

    /// Returns the smaller radius in metres of its fullest section, which sets how wide its joints
    /// blend.
    pub fn radius(&self) -> f32 {
        let rows = &self.rows[..self.count];
        let radius = |r: &Row| r.values[0].min(0.5 * (r.values[1] - r.values[2]));
        rows.iter().map(radius).fold(self.thin, f32::max)
    }
}
