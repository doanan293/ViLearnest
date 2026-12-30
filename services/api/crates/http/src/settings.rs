//! Settings, read from the environment once at start.

use figment::{
    Figment,
    providers::{Env, Serialized},
};
use serde::{Deserialize, Serialize};

/// Values that differ per deployment.
#[derive(Debug, Deserialize, Serialize)]
pub struct Settings {
    /// Port the server listens on.
    pub port: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self { port: 5000 }
    }
}

impl Settings {
    /// Reads the settings from the environment.
    ///
    /// # Errors
    ///
    /// Returns the name of the variable that is missing or has the wrong form.
    pub fn from_env() -> Result<Self, Box<figment::Error>> {
        Figment::from(Serialized::defaults(Self::default()))
            .merge(Env::raw())
            .extract()
            .map_err(Box::new)
    }
}
