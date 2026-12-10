use mchose_core::profile::{export_profile, import_profile, ProfileError};
use mchose_core::settings::{Action, ButtonId, KeyCombo, Lod, Settings};

fn customised() -> Settings {
    let mut s = Settings::a5_v2_ultra_defaults();
    s.buttons.insert(ButtonId::Forward, Action::VolumeUp);
    s.buttons.insert(
        ButtonId::Back,
        Action::Key(KeyCombo { ctrl: true, shift: false, alt: false, meta: false, key: "C".into() }),
    );
    s.dpi_stages = vec![400, 800, 1600, 3200, 26000];
    s.active_stage = 4;
    s.polling_hz = 8000;
    s.lod = Lod::Mm07;
    s.debounce_ms = 2;
    s.motion_sync = false;
    s
}

#[test]
fn exported_profile_imports_back_to_the_same_settings() {
    let original = customised();
    let json = export_profile(&original);
    assert_eq!(import_profile(&json).unwrap(), original);
}

#[test]
fn profile_from_a_newer_app_version_is_rejected() {
    let json = r#"{"format":"mchose-sense/profile","version":99,"settings":{}}"#;
    assert_eq!(import_profile(json), Err(ProfileError::UnsupportedVersion(99)));
}

#[test]
fn file_that_is_not_a_profile_is_rejected() {
    let json = r#"{"hello":"world"}"#;
    assert!(matches!(import_profile(json), Err(ProfileError::NotAProfile)));
}
