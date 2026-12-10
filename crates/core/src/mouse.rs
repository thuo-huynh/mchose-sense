//! The `Mouse` controller: the single seam the GUI and CLI use.

use std::time::{Duration, Instant};

use crate::device::DeviceModel;
use crate::settings::{Action, ButtonId, Lod, SensorFlag, Settings};
use crate::transport::{HidTransport, TransportError};

/// How long the user must stop adjusting before changes are written to the mouse.
pub const QUIET_PERIOD: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WriteError {
    #[error("the protocol for this mouse has not been captured yet, nothing was sent")]
    ProtocolNotCaptured,
    #[error(transparent)]
    Transport(#[from] TransportError),
}

/// Where auto-apply stands, for the status line at the top of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteStatus {
    /// No edits since the app started.
    Idle,
    /// Edits are waiting for the quiet period to pass.
    Pending,
    Saved,
    Failed(WriteError),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingError {
    #[error("DPI must be between {min} and {max}")]
    DpiOutOfRange { min: u32, max: u32 },
    #[error("DPI must be a multiple of {step}")]
    DpiNotOnStep { step: u32 },
    #[error("this mouse has only {max} DPI stages")]
    NoSuchDpiStage { max: usize },
    #[error("this mouse does not support {0} Hz")]
    UnsupportedPollingRate(u32),
    #[error("debounce must be at most {max} ms")]
    DebounceOutOfRange { max: u8 },
}

pub struct Mouse<T: HidTransport> {
    transport: T,
    model: &'static DeviceModel,
    settings: Settings,
    last_edit: Option<Instant>,
    status: WriteStatus,
}

impl<T: HidTransport> Mouse<T> {
    pub fn new(transport: T, model: &'static DeviceModel) -> Self {
        Mouse { transport, model, settings: (model.defaults)(), last_edit: None, status: WriteStatus::Idle }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn model(&self) -> &'static DeviceModel {
        self.model
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn status(&self) -> &WriteStatus {
        &self.status
    }

    /// Call regularly (e.g. every frame). Writes pending edits once the user has
    /// stopped adjusting for [`QUIET_PERIOD`].
    pub fn tick(&mut self, now: Instant) -> WriteStatus {
        if let Some(last) = self.last_edit {
            if now.duration_since(last) >= QUIET_PERIOD {
                self.last_edit = None;
                self.status = match self.write_all() {
                    Ok(()) => WriteStatus::Saved,
                    Err(e) => WriteStatus::Failed(e),
                };
            }
        }
        self.status.clone()
    }

    fn write_all(&mut self) -> Result<(), WriteError> {
        let encode = self.model.encode.ok_or(WriteError::ProtocolNotCaptured)?;
        for report in encode(&self.settings) {
            self.transport.write(&report)?;
        }
        Ok(())
    }

    pub fn set_dpi_stage(&mut self, stage: usize, dpi: u32, now: Instant) -> Result<(), SettingError> {
        let m = self.model;
        if stage >= m.max_dpi_stages || stage >= self.settings.dpi_stages.len() {
            return Err(SettingError::NoSuchDpiStage { max: m.max_dpi_stages });
        }
        if dpi < m.dpi_min || dpi > m.dpi_max {
            return Err(SettingError::DpiOutOfRange { min: m.dpi_min, max: m.dpi_max });
        }
        if !dpi.is_multiple_of(m.dpi_step) {
            return Err(SettingError::DpiNotOnStep { step: m.dpi_step });
        }
        self.settings.dpi_stages[stage] = dpi;
        self.edited(now);
        Ok(())
    }

    pub fn set_active_dpi_stage(&mut self, stage: usize, now: Instant) -> Result<(), SettingError> {
        if stage >= self.settings.dpi_stages.len() {
            return Err(SettingError::NoSuchDpiStage { max: self.model.max_dpi_stages });
        }
        self.settings.active_stage = stage;
        self.edited(now);
        Ok(())
    }

    pub fn assign_button(&mut self, button: ButtonId, action: Action, now: Instant) -> Result<(), SettingError> {
        self.settings.buttons.insert(button, action);
        self.edited(now);
        Ok(())
    }

    pub fn set_polling_rate(&mut self, hz: u32, now: Instant) -> Result<(), SettingError> {
        if !self.model.polling_rates.contains(&hz) {
            return Err(SettingError::UnsupportedPollingRate(hz));
        }
        self.settings.polling_hz = hz;
        self.edited(now);
        Ok(())
    }

    pub fn set_debounce(&mut self, ms: u8, now: Instant) -> Result<(), SettingError> {
        if ms > self.model.max_debounce_ms {
            return Err(SettingError::DebounceOutOfRange { max: self.model.max_debounce_ms });
        }
        self.settings.debounce_ms = ms;
        self.edited(now);
        Ok(())
    }

    pub fn set_lod(&mut self, lod: Lod, now: Instant) {
        self.settings.lod = lod;
        self.edited(now);
    }

    pub fn set_sensor_flag(&mut self, flag: SensorFlag, on: bool, now: Instant) {
        self.settings.set_sensor_flag(flag, on);
        self.edited(now);
    }

    pub fn set_sleep_timeout(&mut self, secs: u32, now: Instant) {
        self.settings.sleep_secs = secs;
        self.edited(now);
    }

    pub fn set_dpi_over_bluetooth(&mut self, on: bool, now: Instant) {
        self.settings.dpi_over_bluetooth = on;
        self.edited(now);
    }

    /// Replace every setting, e.g. after importing a profile. Settings that break
    /// the model's limits are rejected and nothing changes.
    pub fn replace_settings(&mut self, settings: Settings, now: Instant) -> Result<(), SettingError> {
        self.check(&settings)?;
        self.settings = settings;
        self.edited(now);
        Ok(())
    }

    fn check(&self, s: &Settings) -> Result<(), SettingError> {
        let m = self.model;
        if s.dpi_stages.is_empty() || s.dpi_stages.len() > m.max_dpi_stages || s.active_stage >= s.dpi_stages.len() {
            return Err(SettingError::NoSuchDpiStage { max: m.max_dpi_stages });
        }
        for &dpi in &s.dpi_stages {
            if dpi < m.dpi_min || dpi > m.dpi_max {
                return Err(SettingError::DpiOutOfRange { min: m.dpi_min, max: m.dpi_max });
            }
            if !dpi.is_multiple_of(m.dpi_step) {
                return Err(SettingError::DpiNotOnStep { step: m.dpi_step });
            }
        }
        if !m.polling_rates.contains(&s.polling_hz) {
            return Err(SettingError::UnsupportedPollingRate(s.polling_hz));
        }
        if s.debounce_ms > m.max_debounce_ms {
            return Err(SettingError::DebounceOutOfRange { max: m.max_debounce_ms });
        }
        Ok(())
    }

    pub fn restore_defaults(&mut self, now: Instant) {
        self.settings = (self.model.defaults)();
        self.edited(now);
    }

    fn edited(&mut self, now: Instant) {
        self.last_edit = Some(now);
        self.status = WriteStatus::Pending;
    }
}
