mod fake;

use std::time::{Duration, Instant};

use fake::FakeTransport;
use mchose_core::device::A5_V2_ULTRA;
use mchose_core::mouse::{Mouse, SettingError};

fn mouse() -> Mouse<FakeTransport> {
    Mouse::new(FakeTransport::default(), &A5_V2_ULTRA)
}

#[test]
fn setting_a_dpi_stage_changes_that_stage() {
    let mut m = mouse();
    m.set_dpi_stage(1, 1600, Instant::now()).unwrap();
    assert_eq!(m.settings().dpi_stages[1], 1600);
}

#[test]
fn dpi_outside_the_models_range_is_rejected_and_nothing_changes() {
    let mut m = mouse();
    let err = m.set_dpi_stage(1, 30050, Instant::now()).unwrap_err();
    assert_eq!(err, SettingError::DpiOutOfRange { min: 50, max: 30000 });
    assert_eq!(m.settings().dpi_stages[1], 800);
}

#[test]
fn dpi_must_be_a_multiple_of_the_models_step() {
    let mut m = mouse();
    assert_eq!(m.set_dpi_stage(1, 1625, Instant::now()), Err(SettingError::DpiNotOnStep { step: 50 }));
}

#[test]
fn a_stage_beyond_the_models_stage_count_is_rejected() {
    let mut m = mouse();
    assert_eq!(m.set_dpi_stage(5, 800, Instant::now()), Err(SettingError::NoSuchDpiStage { max: 5 }));
}

#[test]
fn polling_rate_the_model_does_not_support_is_rejected() {
    let mut m = mouse();
    assert_eq!(m.set_polling_rate(3000, Instant::now()), Err(SettingError::UnsupportedPollingRate(3000)));
    m.set_polling_rate(8000, Instant::now()).unwrap();
    assert_eq!(m.settings().polling_hz, 8000);
}

#[test]
fn assigning_an_action_to_a_button_remaps_it() {
    use mchose_core::settings::{Action, ButtonId};
    let mut m = mouse();
    m.assign_button(ButtonId::Forward, Action::VolumeUp, Instant::now()).unwrap();
    assert_eq!(m.settings().buttons[&ButtonId::Forward], Action::VolumeUp);
}

#[test]
fn active_dpi_stage_must_exist() {
    let mut m = mouse();
    assert_eq!(m.set_active_dpi_stage(7, Instant::now()), Err(SettingError::NoSuchDpiStage { max: 5 }));
    m.set_active_dpi_stage(3, Instant::now()).unwrap();
    assert_eq!(m.settings().active_stage, 3);
}

#[test]
fn debounce_above_the_supported_maximum_is_rejected() {
    let mut m = mouse();
    assert_eq!(m.set_debounce(21, Instant::now()), Err(SettingError::DebounceOutOfRange { max: 20 }));
    m.set_debounce(0, Instant::now()).unwrap();
    assert_eq!(m.settings().debounce_ms, 0);
}

mod auto_apply {
    use super::*;
    use mchose_core::mouse::{WriteError, WriteStatus};

    const MS: fn(u64) -> Duration = Duration::from_millis;

    #[test]
    fn nothing_is_written_while_the_user_is_still_adjusting() {
        let t0 = Instant::now();
        let mut m = mouse();
        m.set_dpi_stage(1, 1000, t0).unwrap();
        m.set_dpi_stage(1, 1200, t0 + MS(100)).unwrap();
        assert_eq!(m.tick(t0 + MS(350)), WriteStatus::Pending);
        assert!(m.transport().sent.is_empty());
    }

    #[test]
    fn quiet_period_after_the_last_edit_triggers_one_write_attempt() {
        let t0 = Instant::now();
        let mut m = mouse();
        m.set_dpi_stage(1, 1000, t0).unwrap();
        m.set_dpi_stage(1, 1200, t0 + MS(100)).unwrap();
        // The A5 V2 Ultra protocol has not been captured yet, so the write must fail
        // loudly without sending guessed bytes, and keep what the user set.
        let status = m.tick(t0 + MS(400));
        assert_eq!(status, WriteStatus::Failed(WriteError::ProtocolNotCaptured));
        assert!(m.transport().sent.is_empty());
        assert_eq!(m.settings().dpi_stages[1], 1200);
    }

    #[test]
    fn a_finished_attempt_is_not_repeated_without_new_edits() {
        let t0 = Instant::now();
        let mut m = mouse();
        m.set_debounce(2, t0).unwrap();
        let first = m.tick(t0 + MS(300));
        assert_eq!(m.tick(t0 + MS(5000)), first);
        assert!(m.transport().sent.is_empty());
    }

    #[test]
    fn a_fresh_mouse_with_no_edits_is_idle() {
        let mut m = mouse();
        assert_eq!(m.tick(Instant::now()), WriteStatus::Idle);
    }
}

mod replacing_all_settings {
    use super::*;
    use mchose_core::settings::Settings;

    #[test]
    fn settings_from_a_profile_that_break_the_models_limits_are_rejected() {
        let mut m = mouse();
        let mut bad = Settings::a5_v2_ultra_defaults();
        bad.dpi_stages = vec![400, 800];
        bad.active_stage = 3;
        assert_eq!(m.replace_settings(bad, Instant::now()), Err(SettingError::NoSuchDpiStage { max: 5 }));

        let mut bad = Settings::a5_v2_ultra_defaults();
        bad.dpi_stages[0] = 40000;
        assert_eq!(
            m.replace_settings(bad, Instant::now()),
            Err(SettingError::DpiOutOfRange { min: 50, max: 30000 })
        );

        let mut bad = Settings::a5_v2_ultra_defaults();
        bad.polling_hz = 3000;
        assert_eq!(m.replace_settings(bad, Instant::now()), Err(SettingError::UnsupportedPollingRate(3000)));

        assert_eq!(m.settings(), &Settings::a5_v2_ultra_defaults());
    }

    #[test]
    fn valid_settings_from_a_profile_replace_everything() {
        let mut m = mouse();
        let mut good = Settings::a5_v2_ultra_defaults();
        good.dpi_stages = vec![1000, 2000];
        good.active_stage = 1;
        m.replace_settings(good.clone(), Instant::now()).unwrap();
        assert_eq!(m.settings(), &good);
    }
}
