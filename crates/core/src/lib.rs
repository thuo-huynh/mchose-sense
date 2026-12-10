//! Core of mchose-sense: device descriptions, settings and the `Mouse` controller.
//!
//! The GUI and CLI talk only to [`mouse::Mouse`]; `Mouse` talks to the hardware only
//! through [`transport::HidTransport`].

pub mod device;
pub mod mouse;
pub mod profile;
pub mod settings;
pub mod transport;
