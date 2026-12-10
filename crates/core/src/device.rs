//! Static descriptions of supported MCHOSE models.

use crate::settings::{ButtonId, Settings};

/// USB/Bluetooth identity of one way a model can be connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidId {
    pub vendor_id: u16,
    pub product_id: u16,
}

/// Turns settings into the HID reports that store them on the mouse.
pub type Encoder = fn(&Settings) -> Vec<Vec<u8>>;

#[derive(Debug)]
pub struct DeviceModel {
    pub name: &'static str,
    pub buttons: &'static [ButtonId],
    pub dpi_min: u32,
    pub dpi_max: u32,
    pub dpi_step: u32,
    pub max_dpi_stages: usize,
    pub polling_rates: &'static [u32],
    pub max_debounce_ms: u8,
    /// Known VID/PIDs. Empty until confirmed with `mchose-sense probe` on real hardware.
    pub ids: &'static [HidId],
    pub defaults: fn() -> Settings,
    /// Turns settings into the vendor reports that store them on the mouse.
    /// `None` until the model's protocol has been captured from M HUB and checked
    /// against fixtures: we never send guessed bytes to a mouse.
    pub encode: Option<Encoder>,
}

pub static A5_V2_ULTRA: DeviceModel = DeviceModel {
    name: "A5 V2 Ultra",
    buttons: &[ButtonId::Left, ButtonId::Right, ButtonId::Middle, ButtonId::Forward, ButtonId::Back],
    dpi_min: 50,
    dpi_max: 30000,
    dpi_step: 50,
    max_dpi_stages: 5,
    polling_rates: &[500, 1000, 2000, 4000, 8000],
    max_debounce_ms: 20,
    ids: &[],
    defaults: Settings::a5_v2_ultra_defaults,
    encode: None,
};

pub static MODELS: &[&DeviceModel] = &[&A5_V2_ULTRA];
