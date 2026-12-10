//! The only way `Mouse` reaches the hardware.

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransportError {
    #[error("the mouse did not answer in time")]
    Timeout,
    #[error("the mouse was disconnected")]
    Disconnected,
    #[error("permission denied opening the HID device")]
    PermissionDenied,
    #[error("HID error: {0}")]
    Other(String),
}

/// A HID interface that carries the vendor configuration reports.
pub trait HidTransport {
    /// Send one report. The first byte is the report ID (0 if the device uses none).
    fn write(&mut self, report: &[u8]) -> Result<(), TransportError>;
    /// Read one input report into `buf`, waiting at most `timeout_ms`.
    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, TransportError>;
}

impl<T: HidTransport + ?Sized> HidTransport for Box<T> {
    fn write(&mut self, report: &[u8]) -> Result<(), TransportError> {
        (**self).write(report)
    }

    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, TransportError> {
        (**self).read(buf, timeout_ms)
    }
}

/// Stand-in used when no supported mouse is connected: every call reports
/// [`TransportError::Disconnected`].
pub struct Disconnected;

impl HidTransport for Disconnected {
    fn write(&mut self, _report: &[u8]) -> Result<(), TransportError> {
        Err(TransportError::Disconnected)
    }

    fn read(&mut self, _buf: &mut [u8], _timeout_ms: i32) -> Result<usize, TransportError> {
        Err(TransportError::Disconnected)
    }
}
