//! Intent-level settings of a MCHOSE mouse, independent of the wire protocol.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A physical button on the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonId {
    Left,
    Right,
    Middle,
    /// Front side button ("Advanced" in M HUB).
    Forward,
    /// Rear side button.
    Back,
}

/// A keyboard key plus modifiers, e.g. Ctrl+C.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyCombo {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    /// Key name, e.g. "C", "F5", "Enter".
    pub key: String,
}

/// What a button does when pressed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "combo")]
pub enum Action {
    LeftClick,
    RightClick,
    MiddleClick,
    Forward,
    Back,
    ScrollUp,
    ScrollDown,
    DpiUp,
    DpiDown,
    DpiCycle,
    /// Hold for the lowest DPI stage, release to restore.
    DpiSniper,
    PlayPause,
    Mute,
    VolumeUp,
    VolumeDown,
    NextTrack,
    PrevTrack,
    Key(KeyCombo),
    Disabled,
}

/// Lift-off distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lod {
    Mm07,
    Mm1,
    Mm2,
}

/// A sensor feature that can be switched on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorFlag {
    MotionSync,
    AngleSnapping,
    RippleControl,
}

/// Everything the app lets the user configure on one onboard profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub buttons: BTreeMap<ButtonId, Action>,
    /// DPI value of each stage, in the order the DPI button cycles through them.
    pub dpi_stages: Vec<u32>,
    /// Index into `dpi_stages`.
    pub active_stage: usize,
    pub polling_hz: u32,
    pub lod: Lod,
    pub debounce_ms: u8,
    pub motion_sync: bool,
    pub angle_snapping: bool,
    pub ripple_control: bool,
    pub sleep_secs: u32,
    /// Experimental: also apply the DPI table when connected over Bluetooth.
    pub dpi_over_bluetooth: bool,
}

impl Settings {
    /// Factory defaults as shown by M HUB for the A5 V2 Ultra.
    pub fn a5_v2_ultra_defaults() -> Self {
        let buttons = BTreeMap::from([
            (ButtonId::Left, Action::LeftClick),
            (ButtonId::Right, Action::RightClick),
            (ButtonId::Middle, Action::MiddleClick),
            (ButtonId::Forward, Action::Forward),
            (ButtonId::Back, Action::Back),
        ]);
        Settings {
            buttons,
            dpi_stages: vec![400, 800, 1600, 3200, 6400],
            active_stage: 1,
            polling_hz: 1000,
            lod: Lod::Mm1,
            debounce_ms: 4,
            motion_sync: true,
            angle_snapping: false,
            ripple_control: false,
            sleep_secs: 60,
            dpi_over_bluetooth: false,
        }
    }

    pub fn sensor_flag(&self, flag: SensorFlag) -> bool {
        match flag {
            SensorFlag::MotionSync => self.motion_sync,
            SensorFlag::AngleSnapping => self.angle_snapping,
            SensorFlag::RippleControl => self.ripple_control,
        }
    }

    pub fn set_sensor_flag(&mut self, flag: SensorFlag, on: bool) {
        match flag {
            SensorFlag::MotionSync => self.motion_sync = on,
            SensorFlag::AngleSnapping => self.angle_snapping = on,
            SensorFlag::RippleControl => self.ripple_control = on,
        }
    }
}
