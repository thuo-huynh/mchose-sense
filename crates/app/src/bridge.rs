//! Everything the window sees (a [`Snapshot`]) and everything it may ask for (an [`Action`]).
//! Keep in step with `ui/src/bridge.ts`.

use std::time::Instant;

use mchose_core::device::DeviceModel;
use mchose_core::mouse::{Mouse, SettingError, WriteError, WriteStatus};
use mchose_core::settings::{Action as ButtonAction, ButtonId, Lod, SensorFlag, Settings};
use mchose_core::transport::{HidTransport, TransportError};
use serde::{Deserialize, Serialize};

/// What the mouse can do, so the window offers only valid values.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub name: &'static str,
    pub image: &'static str,
    pub buttons: Vec<ButtonId>,
    pub dpi_min: u32,
    pub dpi_max: u32,
    pub dpi_step: u32,
    pub max_dpi_stages: usize,
    pub polling_rates: Vec<u32>,
    pub max_debounce_ms: u8,
}

impl Model {
    fn of(m: &'static DeviceModel) -> Self {
        Model {
            name: m.name,
            image: "a5-v2-ultra.png",
            buttons: m.buttons.to_vec(),
            dpi_min: m.dpi_min,
            dpi_max: m.dpi_max,
            dpi_step: m.dpi_step,
            max_dpi_stages: m.max_dpi_stages,
            polling_rates: m.polling_rates.to_vec(),
            max_debounce_ms: m.max_debounce_ms,
        }
    }
}

/// Where writing to the mouse stands.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// Nothing changed since the app started.
    Idle,
    /// Waiting for the user to stop adjusting.
    Pending,
    Saved,
    /// The mouse's protocol is not captured yet, so nothing was sent.
    NotCaptured,
    /// Linux: no permission to open the mouse.
    NoPermission,
    Failed,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub connected: bool,
    pub status: Status,
    /// The error behind `Failed`, in English from the core crate.
    pub status_detail: Option<String>,
    pub model: Model,
    pub settings: Settings,
}

pub fn snapshot<T: HidTransport>(mouse: &Mouse<T>, connected: bool) -> Snapshot {
    let (status, status_detail) = match mouse.status() {
        WriteStatus::Idle => (Status::Idle, None),
        WriteStatus::Pending => (Status::Pending, None),
        WriteStatus::Saved => (Status::Saved, None),
        WriteStatus::Failed(WriteError::ProtocolNotCaptured) => (Status::NotCaptured, None),
        WriteStatus::Failed(WriteError::Transport(TransportError::PermissionDenied)) => {
            (Status::NoPermission, None)
        }
        WriteStatus::Failed(e) => (Status::Failed, Some(e.to_string())),
    };
    Snapshot {
        connected,
        status,
        status_detail,
        model: Model::of(mouse.model()),
        settings: mouse.settings().clone(),
    }
}

/// A change the window asks for.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Action {
    AssignButton {
        button: ButtonId,
        action: ButtonAction,
    },
    DpiStage {
        stage: usize,
        dpi: u32,
    },
    ActiveStage {
        stage: usize,
    },
    PollingRate {
        hz: u32,
    },
    Debounce {
        ms: u8,
    },
    Lod {
        lod: Lod,
    },
    SensorFlag {
        flag: SensorFlag,
        on: bool,
    },
    Sleep {
        secs: u32,
    },
    DpiOverBluetooth {
        on: bool,
    },
    RestoreDefaults,
}

/// Applies an [`Action`]; the mouse writes it on its own once the user stops adjusting.
pub fn apply<T: HidTransport>(
    mouse: &mut Mouse<T>,
    action: Action,
    now: Instant,
) -> Result<(), SettingError> {
    match action {
        Action::AssignButton { button, action } => mouse.assign_button(button, action, now),
        Action::DpiStage { stage, dpi } => mouse.set_dpi_stage(stage, dpi, now),
        Action::ActiveStage { stage } => mouse.set_active_dpi_stage(stage, now),
        Action::PollingRate { hz } => mouse.set_polling_rate(hz, now),
        Action::Debounce { ms } => mouse.set_debounce(ms, now),
        Action::Lod { lod } => {
            mouse.set_lod(lod, now);
            Ok(())
        }
        Action::SensorFlag { flag, on } => {
            mouse.set_sensor_flag(flag, on, now);
            Ok(())
        }
        Action::Sleep { secs } => {
            mouse.set_sleep_timeout(secs, now);
            Ok(())
        }
        Action::DpiOverBluetooth { on } => {
            mouse.set_dpi_over_bluetooth(on, now);
            Ok(())
        }
        Action::RestoreDefaults => {
            mouse.restore_defaults(now);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mchose_core::device::A5_V2_ULTRA;
    use mchose_core::transport::Disconnected;
    use std::time::Duration;

    fn act(mouse: &mut Mouse<Disconnected>, json: &str) -> Result<(), SettingError> {
        let action: Action = serde_json::from_str(json).expect("the window's JSON parses");
        apply(mouse, action, Instant::now())
    }

    #[test]
    fn the_windows_actions_change_the_settings() {
        let mut mouse = Mouse::new(Disconnected, &A5_V2_ULTRA);
        act(&mut mouse, r#"{"type":"dpiStage","stage":2,"dpi":2400}"#).unwrap();
        act(&mut mouse, r#"{"type":"activeStage","stage":2}"#).unwrap();
        act(&mut mouse, r#"{"type":"pollingRate","hz":4000}"#).unwrap();
        act(
            &mut mouse,
            r#"{"type":"assignButton","button":"back","action":{"type":"dpi_cycle"}}"#,
        )
        .unwrap();
        act(
            &mut mouse,
            r#"{"type":"sensorFlag","flag":"angle_snapping","on":true}"#,
        )
        .unwrap();
        act(&mut mouse, r#"{"type":"lod","lod":"mm2"}"#).unwrap();
        let s = mouse.settings();
        assert_eq!(s.dpi_stages[2], 2400);
        assert_eq!(s.active_stage, 2);
        assert_eq!(s.polling_hz, 4000);
        assert_eq!(s.buttons[&ButtonId::Back], ButtonAction::DpiCycle);
        assert!(s.angle_snapping);
        assert_eq!(s.lod, Lod::Mm2);
    }

    #[test]
    fn a_value_the_mouse_cannot_take_is_refused() {
        let mut mouse = Mouse::new(Disconnected, &A5_V2_ULTRA);
        assert!(act(&mut mouse, r#"{"type":"dpiStage","stage":0,"dpi":123}"#).is_err());
        assert!(act(&mut mouse, r#"{"type":"pollingRate","hz":250}"#).is_err());
        assert_eq!(mouse.settings(), &Settings::a5_v2_ultra_defaults());
    }

    #[test]
    fn the_snapshot_says_nothing_was_sent_while_the_protocol_is_missing() {
        let mut mouse = Mouse::new(Disconnected, &A5_V2_ULTRA);
        let start = Instant::now();
        apply(&mut mouse, Action::Debounce { ms: 8 }, start).unwrap();
        assert_eq!(snapshot(&mouse, false).status, Status::Pending);
        mouse.tick(start + Duration::from_millis(400));
        let snap = snapshot(&mouse, false);
        assert_eq!(snap.status, Status::NotCaptured);
        assert_eq!(snap.model.name, "A5 V2 Ultra");
        assert_eq!(snap.settings.debounce_ms, 8);
    }
}
