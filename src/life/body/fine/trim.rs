//! The trim of a skin: the corners that are no hide, such as teeth, gums, a tongue, a nose pad,
//! nostrils and lids. A skin is cut in two along them, so its hide can be drawn with the surface of
//! its covering and its trim plain.

use bevy::math::Vec3;

use super::sheet::Skin;

impl Skin {
    /// Marks every corner from `first` on as trim where `bare` of its place and its normal says so,
    /// and as hide elsewhere.
    pub fn mark(&mut self, first: usize, bare: impl Fn(Vec3, Vec3) -> bool) {
        let first = first.min(self.points.len());
        let places = self.points[first..].iter().zip(&self.normals[first..]);
        let marks: Vec<bool> = places.map(|(p, n)| bare(*p, *n)).collect();
        self.trim.resize(first, false);
        self.trim.extend(marks);
    }

    /// Returns the skin cut in two, its hide and its trim: every triangle goes to the side most of
    /// its corners are on, and each piece keeps only its own corners. Shells of fur count as hide,
    /// and neither piece says which of its corners are fur: cut a skin grown without shells.
    pub fn parted(&self) -> (Skin, Skin) {
        let trim = |corner: u32| self.trim.get(corner as usize).copied().unwrap_or(false);
        let triangles = self.corners.as_chunks::<3>().0.iter();
        let sides: Vec<bool> = triangles
            .map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(trim);
                if b == c { b } else { a }
            })
            .collect();
        (self.piece(&sides, false), self.piece(&sides, true))
    }

    /// Returns the piece made of the triangles whose side in `sides` is `side`.
    fn piece(&self, sides: &[bool], side: bool) -> Skin {
        let mut index = vec![u32::MAX; self.points.len()];
        let mut out = Skin::default();
        let triangles = self.corners.as_chunks::<3>().0.iter().zip(sides);
        for (t, _) in triangles.filter(|(_, s)| **s == side) {
            for &c in t {
                let slot = &mut index[c as usize];
                if *slot == u32::MAX {
                    *slot = out.points.len() as u32;
                    out.take(self, c as usize);
                }
                out.corners.push(*slot);
            }
        }
        out
    }

    /// Copies corner `i` of `from`, with everything it carries, to the end of the skin.
    fn take(&mut self, from: &Skin, i: usize) {
        self.points.push(from.points[i]);
        self.normals.push(from.normals[i]);
        self.tangents.extend(from.tangents.get(i));
        self.uvs.extend(from.uvs.get(i));
        self.colours.extend(from.colours.get(i));
        self.trim.push(from.trim.get(i).copied().unwrap_or(false));
    }
}
