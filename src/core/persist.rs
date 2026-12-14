//! The persistent state of the launcher.
//!
//! The configuration of the games lives in `config.xml` (the format of the
//! Windows launcher), everything that is specific to Linux lives in
//! `settings.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The runtime that is used to start the games.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSettings {
    /// How the runtime is selected: `auto`, `proton`, `wine` or `custom`.
    #[serde(default = "default_runtime_kind")]
    pub kind: String,
    /// The Proton build the user selected.
    #[serde(default)]
    pub proton_path: Option<String>,
    /// The Wine installation the user selected.
    #[serde(default)]
    pub wine_path: Option<String>,
    /// A custom command; `{exe}` and `{args}` are replaced.
    #[serde(default)]
    pub custom_command: String,
    /// The Proton compatibility data directory.
    #[serde(default)]
    pub compat_data_path: Option<String>,
    /// The Wine prefix that is used by plain Wine.
    #[serde(default)]
    pub wine_prefix: Option<String>,
    /// The value of the `WINEDLLOVERRIDES` environment variable.
    #[serde(default)]
    pub wine_dll_overrides: String,
    /// Additional environment variables.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

fn default_runtime_kind() -> String {
    "auto".to_string()
}

impl Default for RuntimeSettings {
    fn default() -> Self {
        Self {
            kind: default_runtime_kind(),
            proton_path: None,
            wine_path: None,
            custom_command: String::new(),
            compat_data_path: None,
            wine_prefix: None,
            wine_dll_overrides: String::new(),
            env: BTreeMap::new(),
        }
    }
}

/// The Linux specific settings of the launcher.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// An alternative location of `config.xml`.
    #[serde(default)]
    pub config_path: Option<String>,
    /// The folder that holds the SmartSteamEmu binaries.
    #[serde(default)]
    pub sse_folder: Option<String>,
    /// The runtime settings.
    #[serde(default)]
    pub runtime: RuntimeSettings,
}

/// Reads the settings from a JSON document.
pub fn parse_settings(text: &str) -> AppSettings {
    serde_json::from_str(text).unwrap_or_default()
}

/// Serialises the settings into a JSON document.
pub fn serialise_settings(settings: &AppSettings) -> String {
    serde_json::to_string_pretty(settings).unwrap_or_default() + "\n"
}

/// Reads the settings from a file (the defaults are used when it is missing).
pub fn load_settings(path: &Path) -> AppSettings {
    match fs::read_to_string(path) {
        Ok(text) => parse_settings(&text),
        Err(_) => AppSettings::default(),
    }
}

/// Writes the settings to a file.
pub fn save_settings(path: &Path, settings: &AppSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serialise_settings(settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_the_settings() {
        let mut runtime = RuntimeSettings {
            kind: "proton".into(),
            proton_path: Some("/usr/share/proton/proton".into()),
            wine_dll_overrides: "winemenubuilder.exe=d".into(),
            ..Default::default()
        };
        runtime.env.insert(
            "STEAM_COMPAT_CLIENT_INSTALL_PATH".into(),
            "/usr/share/steam".into(),
        );
        let settings = AppSettings {
            config_path: Some("/tmp/config.xml".into()),
            runtime,
            ..Default::default()
        };

        let text = serialise_settings(&settings);
        assert_eq!(parse_settings(&text), settings);
    }

    #[test]
    fn falls_back_to_the_defaults() {
        let settings = parse_settings("not json");
        assert_eq!(settings, AppSettings::default());
        assert_eq!(settings.runtime.kind, "auto");
    }
}
