//! Tests of cloud shadows across quality presets and migration from the old `cloud_shadows` key.

use super::{Graphics, Quality, Settings};

/// Cloud shadows are off on Low, Medium and High, enabled on Ultra, and toggling them on High
/// reads as Custom.
#[test]
fn cloud_shadows_follow_the_presets() {
    let own = Graphics::default();
    assert!(!own.lighting.cloud_shade);
    for quality in [Quality::Low, Quality::Medium, Quality::High] {
        assert!(
            !own.with_quality(quality).lighting.cloud_shade,
            "{quality:?}"
        );
    }
    assert!(own.with_quality(Quality::Ultra).lighting.cloud_shade);
    let mut custom = own;
    custom.lighting.cloud_shade = true;
    assert_eq!(custom.quality(), Quality::Custom);
}

/// A file that saved the old `cloud_shadows` on, the old default, loads with the cloud shadows off
/// once, and saving it writes the new key only.
#[test]
fn an_old_cloud_shadow_flag_is_dropped_once() {
    let old = "[graphics.lighting]\ncloud_shadows = true\nauto_exposure = false\n";
    let parsed: Settings = toml::from_str(old).unwrap();
    assert!(!parsed.graphics.lighting.cloud_shade && !parsed.graphics.lighting.auto_exposure);
    let saved = toml::to_string(&parsed).unwrap();
    assert!(
        saved.contains("cloud_shade = false") && !saved.contains("cloud_shadows"),
        "{saved}"
    );
    let mut chosen = parsed;
    chosen.graphics.lighting.cloud_shade = true;
    let again: Settings = toml::from_str(&toml::to_string(&chosen).unwrap()).unwrap();
    assert!(again.graphics.lighting.cloud_shade);
}
