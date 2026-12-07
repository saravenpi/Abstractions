//! The interface font: Magnetik Medium, embedded in the binary and used for all text.
//!
//! The file is `magnetik-medium.otf`, decompressed from `Magnetik-Medium.woff2` in `muse`
//! (Alfredo Marco Pradil, Hanken Design Co., https://hanken.co/eula).
//! It is never drawn bold: no text of the interface sets a weight.

use bevy::prelude::*;

/// Bytes of the interface font file.
pub(super) const INTERFACE_OTF: &[u8] = include_bytes!("../../assets/fonts/magnetik-medium.otf");

/// Makes Magnetik Medium the default font, so that every text uses it without naming it.
/// Does nothing in an app without text.
pub(super) fn load(fonts: Option<ResMut<Assets<Font>>>) {
    if let Some(mut fonts) = fonts
        && let Err(error) =
            fonts.insert(AssetId::default(), Font::from_bytes(INTERFACE_OTF.to_vec()))
    {
        warn!("could not register the interface font: {error}");
    }
}
