//! `hidapi`-backed transport and the `probe` command.

use hidapi::{HidApi, HidDevice, HidError};
use mchose_core::device::{DeviceModel, MODELS};
use mchose_core::transport::{HidTransport, TransportError};

/// Vendor-defined usage pages (0xFF00..=0xFFFF) are where gaming mice put their
/// configuration interface.
fn is_vendor_page(page: u16) -> bool {
    page >= 0xFF00
}

pub struct HidapiTransport {
    device: HidDevice,
}

fn map_err(e: HidError) -> TransportError {
    let text = e.to_string();
    if text.to_lowercase().contains("permission") {
        TransportError::PermissionDenied
    } else {
        TransportError::Other(text)
    }
}

impl HidTransport for HidapiTransport {
    fn write(&mut self, report: &[u8]) -> Result<(), TransportError> {
        self.device.write(report).map(|_| ()).map_err(map_err)
    }

    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, TransportError> {
        match self.device.read_timeout(buf, timeout_ms).map_err(map_err)? {
            0 => Err(TransportError::Timeout),
            n => Ok(n),
        }
    }
}

/// Open the vendor configuration interface of the first supported mouse found.
pub fn open_first() -> Option<(HidapiTransport, &'static DeviceModel)> {
    let api = HidApi::new().ok()?;
    for model in MODELS {
        for id in model.ids {
            let info = api.device_list().find(|d| {
                d.vendor_id() == id.vendor_id
                    && d.product_id() == id.product_id
                    && is_vendor_page(d.usage_page())
            });
            if let Some(info) = info {
                if let Ok(device) = info.open_device(&api) {
                    return Some((HidapiTransport { device }, *model));
                }
            }
        }
    }
    None
}

/// `mchose-sense probe [--all]`: list HID interfaces so we can learn VID/PID and
/// which interface carries the vendor configuration reports.
pub fn probe(all: bool) -> Result<(), String> {
    let api = HidApi::new().map_err(|e| format!("cannot start hidapi: {e}"))?;
    let mut rows: Vec<_> = api
        .device_list()
        .filter(|d| {
            let names = format!(
                "{} {}",
                d.manufacturer_string().unwrap_or_default(),
                d.product_string().unwrap_or_default()
            )
            .to_lowercase();
            all || names.contains("mchose")
                || names.contains("maicong")
                || is_vendor_page(d.usage_page())
        })
        .collect();
    rows.sort_by_key(|d| {
        (
            d.vendor_id(),
            d.product_id(),
            d.interface_number(),
            d.usage_page(),
        )
    });

    if rows.is_empty() {
        println!("Không thấy thiết bị HID nào phù hợp. Thử `mchose-sense probe --all`.");
        return Ok(());
    }
    println!(
        "{:<11} {:>5} {:<12} {:<7} tên",
        "VID:PID", "iface", "usage page", "usage"
    );
    for d in rows {
        let marker = if is_vendor_page(d.usage_page()) {
            "  <- vendor (cấu hình?)"
        } else {
            ""
        };
        println!(
            "{:04x}:{:04x}  {:>5} 0x{:04x}       0x{:04x}  {} {}{}",
            d.vendor_id(),
            d.product_id(),
            d.interface_number(),
            d.usage_page(),
            d.usage(),
            d.manufacturer_string().unwrap_or_default(),
            d.product_string().unwrap_or_default(),
            marker
        );
    }
    Ok(())
}
