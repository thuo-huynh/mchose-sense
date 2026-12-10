//! Export / import of settings as a versioned JSON document.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::settings::Settings;

const FORMAT: &str = "mchose-sense/profile";
const VERSION: u32 = 1;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("file is not a mchose-sense profile")]
    NotAProfile,
    #[error("profile version {0} is newer than this app supports")]
    UnsupportedVersion(u32),
    #[error("profile is damaged: {0}")]
    Invalid(String),
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    settings: Value,
}

pub fn export_profile(settings: &Settings) -> String {
    let env = Envelope {
        format: FORMAT.into(),
        version: VERSION,
        settings: serde_json::to_value(settings).expect("settings always serialise"),
    };
    serde_json::to_string_pretty(&env).expect("envelope always serialises")
}

pub fn import_profile(json: &str) -> Result<Settings, ProfileError> {
    let env: Envelope = serde_json::from_str(json).map_err(|_| ProfileError::NotAProfile)?;
    if env.format != FORMAT {
        return Err(ProfileError::NotAProfile);
    }
    if env.version != VERSION {
        return Err(ProfileError::UnsupportedVersion(env.version));
    }
    serde_json::from_value(env.settings).map_err(|e| ProfileError::Invalid(e.to_string()))
}
