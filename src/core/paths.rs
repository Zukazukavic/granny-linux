//! Filesystem layout of the launcher.
//!
//! ```text
//! ~/.config/sse-linux/config.xml      – shared with the Windows launcher
//! ~/.config/sse-linux/settings.json   – Linux specific settings
//! ~/.local/share/sse-linux/SmartSteamEmu/ – writable copy of the emulator
//! ~/.local/share/sse-linux/logs/      – launcher logs
//! ```
//!
//! The emulator folder has to be writable: the loader writes
//! `SmartSteamEmu.log`, the save games and the avatar into it, which is
//! impossible inside the read-only AppImage mount.

use std::fs;
use std::path::{Path, PathBuf};

/// The directories the launcher works with.
#[derive(Clone, Debug)]
pub struct AppPaths {
    /// Directory that holds `config.xml` and `settings.json`.
    pub config_dir: PathBuf,
    /// Directory that holds the writable SmartSteamEmu copy and the logs.
    pub data_dir: PathBuf,
    /// The SmartSteamEmu folder (loader + emulator DLLs).
    pub sse_folder: PathBuf,
    /// Path of the `config.xml`.
    pub config_path: PathBuf,
    /// Path of the `settings.json`.
    pub settings_path: PathBuf,
    /// Directory of the launcher logs.
    pub log_dir: PathBuf,
}

/// Returns the home directory of the current user.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// Reads an XDG environment variable with a fallback.
fn xdg(env_name: &str, fallback: &str) -> PathBuf {
    match std::env::var_os(env_name) {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => home_dir().join(fallback),
    }
}

/// Builds the paths of the launcher.
pub fn resolve_app_paths() -> AppPaths {
    let config_dir = xdg("XDG_CONFIG_HOME", ".config").join("sse-linux");
    let data_dir = xdg("XDG_DATA_HOME", ".local/share").join("sse-linux");
    AppPaths {
        config_path: config_dir.join("config.xml"),
        settings_path: config_dir.join("settings.json"),
        log_dir: data_dir.join("logs"),
        sse_folder: data_dir.join("SmartSteamEmu"),
        config_dir,
        data_dir,
    }
}

/// Creates a directory (and all of its parents).
pub fn ensure_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)
}

/// The payload files the launcher needs.
#[derive(Clone, Debug)]
pub struct PayloadFiles {
    /// The folder that holds the payload.
    pub folder: PathBuf,
    /// The 32 bit loader.
    pub loader32: PathBuf,
    /// The 64 bit loader.
    pub loader64: PathBuf,
    /// The 32 bit emulator.
    pub dll32: PathBuf,
    /// The 64 bit emulator.
    pub dll64: PathBuf,
    /// The language file of the overlay.
    pub overlay_language: PathBuf,
    /// Whether every required file is present.
    pub complete: bool,
}

/// Where the payload was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadSource {
    /// The folder the user configured.
    User,
    /// The folder that is shipped with the application.
    Bundled,
    /// No usable payload was found.
    Missing,
}

impl PayloadSource {
    /// A short label for the user interface.
    pub fn label(self) -> &'static str {
        match self {
            PayloadSource::User => "User folder",
            PayloadSource::Bundled => "Bundled",
            PayloadSource::Missing => "Missing",
        }
    }
}

/// The result of the payload lookup.
#[derive(Clone, Debug)]
pub struct PayloadStatus {
    /// Where the payload comes from.
    pub source: PayloadSource,
    /// The folder that holds the payload.
    pub folder: PathBuf,
    /// The individual files.
    pub files: Option<PayloadFiles>,
    /// Whether every required file is present.
    pub complete: bool,
}

/// Inspects a folder and returns the payload files it contains.
pub fn inspect_payload(folder: &Path) -> PayloadFiles {
    let loader32 = folder.join("SmartSteamLoader.exe");
    let loader64 = folder.join("SmartSteamLoader_x64.exe");
    let dll32 = folder.join("SmartSteamEmu.dll");
    let dll64 = folder.join("SmartSteamEmu64.dll");
    let overlay_language = folder
        .join("SmartSteamEmu")
        .join("Plugins")
        .join("SSEOverlay")
        .join("Language.ini");
    let complete = loader32.is_file() && loader64.is_file() && dll32.is_file() && dll64.is_file();
    PayloadFiles {
        folder: folder.to_path_buf(),
        loader32,
        loader64,
        dll32,
        dll64,
        overlay_language,
        complete,
    }
}

/// Finds the SmartSteamEmu binaries in the user folder or in the bundle.
pub fn locate_payload(user_folder: Option<&Path>, bundled_folder: Option<&Path>) -> PayloadStatus {
    let mut candidates: Vec<(PathBuf, PayloadSource)> = Vec::new();
    if let Some(folder) = user_folder {
        candidates.push((folder.to_path_buf(), PayloadSource::User));
    }
    if let Some(folder) = bundled_folder {
        candidates.push((folder.to_path_buf(), PayloadSource::Bundled));
    }

    for (folder, source) in &candidates {
        let files = inspect_payload(folder);
        if files.complete {
            return PayloadStatus {
                source: *source,
                folder: folder.clone(),
                files: Some(files),
                complete: true,
            };
        }
    }

    let (folder, files) = match candidates.first() {
        Some((folder, _)) => (folder.clone(), Some(inspect_payload(folder))),
        None => (PathBuf::new(), None),
    };
    PayloadStatus {
        source: PayloadSource::Missing,
        folder,
        files,
        complete: false,
    }
}

/// Recursively copies a directory tree, preserving the executable bit.
pub fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let target = to.join(entry.file_name());
        if file_type.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if file_type.is_symlink() {
            let link = fs::read_link(entry.path())?;
            let _ = fs::remove_file(&target);
            std::os::unix::fs::symlink(link, &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(metadata) = fs::metadata(&target) {
                    let mut permissions = metadata.permissions();
                    permissions.set_mode(permissions.mode() | 0o755);
                    let _ = fs::set_permissions(&target, permissions);
                }
            }
        }
    }
    Ok(())
}

/// Makes sure a writable SmartSteamEmu folder exists.
///
/// When the application ships the emulator binaries they are copied into the
/// user data directory on first run, because the AppImage mount is read-only
/// and the loader needs to write logs and save data next to its DLLs.
pub fn ensure_writable_sse_folder(
    paths: &AppPaths,
    bundled_folder: Option<&Path>,
) -> std::io::Result<(PathBuf, bool)> {
    fs::create_dir_all(&paths.data_dir)?;
    let target = &paths.sse_folder;

    if target.join("SmartSteamEmu.dll").is_file() {
        return Ok((target.clone(), false));
    }

    if let Some(bundled) = bundled_folder {
        if bundled.join("SmartSteamEmu.dll").is_file() {
            copy_tree(bundled, target)?;
            return Ok((target.clone(), true));
        }
    }

    fs::create_dir_all(target)?;
    Ok((target.clone(), false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_inspection_detects_missing_files() {
        let dir = std::env::temp_dir().join("sse-linux-payload-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let files = inspect_payload(&dir);
        assert!(!files.complete);
        fs::write(dir.join("SmartSteamLoader.exe"), b"x").unwrap();
        fs::write(dir.join("SmartSteamLoader_x64.exe"), b"x").unwrap();
        fs::write(dir.join("SmartSteamEmu.dll"), b"x").unwrap();
        fs::write(dir.join("SmartSteamEmu64.dll"), b"x").unwrap();
        let files = inspect_payload(&dir);
        assert!(files.complete);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn payload_lookup_prefers_the_user_folder() {
        let base = std::env::temp_dir().join("sse-linux-payload-lookup");
        let _ = fs::remove_dir_all(&base);
        let user = base.join("user");
        let bundled = base.join("bundled");
        for folder in [&user, &bundled] {
            fs::create_dir_all(folder).unwrap();
            for name in [
                "SmartSteamLoader.exe",
                "SmartSteamLoader_x64.exe",
                "SmartSteamEmu.dll",
                "SmartSteamEmu64.dll",
            ] {
                fs::write(folder.join(name), b"x").unwrap();
            }
        }
        let status = locate_payload(Some(&user), Some(&bundled));
        assert_eq!(status.source, PayloadSource::User);
        assert_eq!(status.folder, user);
        assert!(status.complete);
        let _ = fs::remove_dir_all(&base);
    }
}
