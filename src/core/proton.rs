//! Discovery of the Windows compatibility layers.
//!
//! Proton is the preferred runtime because it ships a modern Wine build with
//! DXVK, but plain Wine works as well.  The search covers every place a
//! Proton build can live on a Linux system:
//!
//! * the compatibility tool directories of Steam (native, Flatpak and system
//!   wide installations), which is where `proton-cachyos-slr` and
//!   `proton-cachyos-native` are installed by the CachyOS packages
//! * the `steamapps/common` folder of every Steam library
//! * the directories of the distribution packages (`/usr/share/steam`,
//!   `/usr/lib/steam`, `/usr/share/proton`, …)
//! * manually installed builds below `/opt`, `~/.opt` and the home directory
//!
//! Only directories that really contain an executable `proton` file are
//! accepted – the name of the directory alone is not a reliable indicator.

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::paths::home_dir;
use crate::core::vdf::{parse_vdf, vdf_string};

/// The kind of a runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeKind {
    /// A Proton build.
    Proton,
    /// A plain Wine installation.
    Wine,
    /// A user defined command.
    Custom,
}

impl RuntimeKind {
    /// A short label for the user interface.
    pub fn label(self) -> &'static str {
        match self {
            RuntimeKind::Proton => "Proton",
            RuntimeKind::Wine => "Wine",
            RuntimeKind::Custom => "Custom",
        }
    }
}

/// Where a runtime was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeSource {
    /// A compatibility tool directory of Steam.
    Steam,
    /// A `steamapps/common` folder of a Steam library.
    SteamLibrary,
    /// A directory of a distribution package.
    System,
    /// A manually installed build.
    Manual,
    /// A user defined runtime.
    User,
}

impl RuntimeSource {
    /// A short label for the user interface.
    pub fn label(self) -> &'static str {
        match self {
            RuntimeSource::Steam => "Steam",
            RuntimeSource::SteamLibrary => "Steam library",
            RuntimeSource::System => "System",
            RuntimeSource::Manual => "Manual",
            RuntimeSource::User => "User",
        }
    }
}

/// A runtime that can execute the SmartSteamEmu loader.
#[derive(Clone, Debug)]
pub struct RuntimeCandidate {
    /// A stable identifier, e.g. `proton:/usr/share/steam/compatibilitytools.d/proton-cachyos-slr`.
    pub id: String,
    /// The kind of the runtime.
    pub kind: RuntimeKind,
    /// The name that is shown in the list.
    pub label: String,
    /// The executable that starts the runtime.
    pub path: PathBuf,
    /// The directory of the installation.
    pub base_dir: PathBuf,
    /// The version of the installation.
    pub version: String,
    /// Where the runtime was found.
    pub source: RuntimeSource,
    /// The full path, shown as the detail of the entry.
    pub detail: String,
    /// Whether the runtime can be used.
    pub usable: bool,
}

impl RuntimeCandidate {
    /// A short description that distinguishes duplicates.
    pub fn description(&self) -> String {
        format!("{} · {}", self.version, self.detail)
    }
}

/// Returns `true` when the path points to an executable file.
pub fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Returns `true` when the directory exists.
fn is_directory(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_dir())
        .unwrap_or(false)
}

/// Lists the entries of a directory (empty when it cannot be read).
fn read_dir_safe(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut result: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    result.sort();
    result
}

/// Reads the version of a Proton installation.
///
/// The `version` file is used first, then the compatibility tool manifests.
pub fn proton_version(dir: &Path) -> String {
    let version_file = dir.join("version");
    if let Ok(content) = fs::read_to_string(&version_file) {
        let trimmed = content.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    for manifest in ["compatibilitytool.vdf", "toolmanifest.vdf"] {
        let path = dir.join(manifest);
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let parsed = parse_vdf(&content);
        for root in ["compatibilitytools", "manifest"] {
            let Some(object) = parsed.get(root).and_then(|value| value.as_object()) else {
                continue;
            };
            // The version is stored in the nested tool description.
            for tool in ["compatibilitytool", "manifest"] {
                let version = vdf_string(object, &[tool, "version"]);
                if !version.is_empty() {
                    return version;
                }
            }
            let version = vdf_string(object, &["version"]);
            if !version.is_empty() {
                return version;
            }
        }
    }

    // Fall back to the numbers that are part of the directory name.
    let name = dir
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut version = String::new();
    for part in name.split(|c: char| !c.is_ascii_digit() && c != '.') {
        let is_version = part.chars().all(|c| c.is_ascii_digit() || c == '.')
            && part.chars().any(|c| c.is_ascii_digit());
        if is_version {
            if !version.is_empty() {
                version.push(' ');
            }
            version.push_str(part);
        }
    }
    if version.is_empty() {
        "unknown".to_string()
    } else {
        version
    }
}

/// The directories that hold the compatibility tools of Steam.
pub fn compatibility_tool_dirs() -> Vec<PathBuf> {
    let home = home_dir();
    let mut dirs = vec![
        home.join(".steam/root/compatibilitytools.d"),
        home.join(".steam/steam/compatibilitytools.d"),
        home.join(".local/share/Steam/compatibilitytools.d"),
        home.join(".var/app/com.valvesoftware.Steam/data/Steam/compatibilitytools.d"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/compatibilitytools.d"),
        home.join(".local/share/Steam/compatibilitytools.d"),
        PathBuf::from("/usr/share/steam/compatibilitytools.d"),
        PathBuf::from("/usr/lib/steam/compatibilitytools.d"),
        PathBuf::from("/usr/local/share/steam/compatibilitytools.d"),
        PathBuf::from("/usr/share/proton/compatibilitytools.d"),
    ];
    dirs.dedup();
    dirs
}

/// The directories that hold the `steamapps/common` folders.
pub fn steam_library_dirs() -> Vec<PathBuf> {
    let home = home_dir();
    vec![
        home.join(".steam/root/steamapps/common"),
        home.join(".steam/steam/steamapps/common"),
        home.join(".local/share/Steam/steamapps/common"),
        home.join(".var/app/com.valvesoftware.Steam/data/Steam/steamapps/common"),
        PathBuf::from("/usr/share/steam/steamapps/common"),
        PathBuf::from("/usr/local/share/steam/steamapps/common"),
    ]
}

/// The directories of the distribution packages and of the manual installs.
pub fn system_proton_dirs() -> Vec<PathBuf> {
    let home = home_dir();
    vec![
        PathBuf::from("/usr/share/steam/steamapps/common"),
        PathBuf::from("/usr/lib/steam/steamapps/common"),
        PathBuf::from("/usr/share/proton"),
        PathBuf::from("/usr/lib/proton"),
        PathBuf::from("/usr/local/share/proton"),
        PathBuf::from("/opt"),
        PathBuf::from("/usr/local/opt"),
        home.join(".opt"),
        home.join("Proton"),
        home.join("Applications"),
        home.join(".proton"),
        home.join(".local/share/proton"),
    ]
}

/// The names that are used by the well known Proton distributions.
fn looks_like_proton(name: &str) -> bool {
    let lowered = name.to_lowercase();
    lowered.starts_with("proton")
        || lowered.starts_with("ge-proton")
        || lowered.starts_with("ge steam")
        || lowered.contains("proton")
}

/// Accepts a directory as a Proton installation.
///
/// The directory has to contain an executable `proton` file – the name of the
/// directory is never trusted on its own.
fn proton_from_dir(dir: &Path, source: RuntimeSource) -> Option<RuntimeCandidate> {
    let script = dir.join("proton");
    if !is_executable_file(&script) {
        return None;
    }
    let version = proton_version(dir);
    let name = dir
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| dir.display().to_string());
    let label = if version == "unknown" {
        name.clone()
    } else {
        format!("{name} {version}")
    };
    Some(RuntimeCandidate {
        id: format!("proton:{}", dir.display()),
        kind: RuntimeKind::Proton,
        label,
        path: script,
        base_dir: dir.to_path_buf(),
        version,
        source,
        detail: dir.display().to_string(),
        usable: true,
    })
}

/// Searches the whole system for Proton installations.
pub fn detect_proton() -> Vec<RuntimeCandidate> {
    let mut found: Vec<RuntimeCandidate> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();

    let consider = |dir: &Path,
                    source: RuntimeSource,
                    found: &mut Vec<RuntimeCandidate>,
                    seen: &mut Vec<PathBuf>| {
        let canonical = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        if seen.contains(&canonical) {
            return;
        }
        seen.push(canonical);
        if let Some(candidate) = proton_from_dir(dir, source) {
            found.push(candidate);
        }
    };

    // 1. The compatibility tool directories of Steam.
    for dir in compatibility_tool_dirs() {
        if !is_directory(&dir) {
            continue;
        }
        for entry in read_dir_safe(&dir) {
            if !is_directory(&entry) {
                continue;
            }
            let name = entry
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if !looks_like_proton(&name) && !entry.join("compatibilitytool.vdf").is_file() {
                continue;
            }
            consider(&entry, RuntimeSource::Steam, &mut found, &mut seen);
        }
    }

    // 2. The `steamapps/common` folder of every Steam library.
    for dir in steam_library_dirs() {
        if !is_directory(&dir) {
            continue;
        }
        for entry in read_dir_safe(&dir) {
            if !is_directory(&entry) {
                continue;
            }
            let name = entry
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if !looks_like_proton(&name) {
                continue;
            }
            consider(&entry, RuntimeSource::SteamLibrary, &mut found, &mut seen);
        }
    }

    // 3. The system directories and the manual installations.
    for dir in system_proton_dirs() {
        if !is_directory(&dir) {
            continue;
        }
        // The directory itself can be a Proton installation …
        if dir.join("proton").is_file() {
            consider(&dir, RuntimeSource::System, &mut found, &mut seen);
            continue;
        }
        // … or it can contain them.
        for entry in read_dir_safe(&dir) {
            if !is_directory(&entry) {
                continue;
            }
            let name = entry
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if !looks_like_proton(&name) {
                continue;
            }
            let source = if dir.starts_with("/usr") || dir.starts_with("/opt") {
                RuntimeSource::System
            } else {
                RuntimeSource::Manual
            };
            consider(&entry, source, &mut found, &mut seen);
        }
    }

    found.sort_by(|a, b| {
        let rank = |candidate: &RuntimeCandidate| -> i32 {
            let name = candidate
                .base_dir
                .file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if name.contains("experimental") || name.contains("bleeding") {
                -1
            } else {
                0
            }
        };
        rank(a)
            .cmp(&rank(b))
            .then_with(|| a.label.cmp(&b.label))
            .then_with(|| a.detail.cmp(&b.detail))
    });

    found
}

/// The Wine installations of the system.
pub fn detect_wine() -> Vec<RuntimeCandidate> {
    let candidates = [
        "/usr/bin/wine",
        "/usr/bin/wine64",
        "/usr/local/bin/wine",
        "/usr/local/bin/wine64",
        "/opt/wine-stable/bin/wine",
        "/opt/wine-staging/bin/wine",
        "/opt/wine-devel/bin/wine",
    ];
    let mut found = Vec::new();
    for candidate in candidates {
        let path = PathBuf::from(candidate);
        if !is_executable_file(&path) {
            continue;
        }
        let base_dir = path.parent().unwrap_or(Path::new("/")).to_path_buf();
        found.push(RuntimeCandidate {
            id: format!("wine:{}", path.display()),
            kind: RuntimeKind::Wine,
            label: format!("Wine ({})", path.display()),
            path,
            base_dir,
            version: "unknown".into(),
            source: RuntimeSource::System,
            detail: candidate.to_string(),
            usable: true,
        });
    }
    found
}

/// Returns every runtime that can be used to execute the loader.
pub fn detect_runtimes() -> Vec<RuntimeCandidate> {
    let mut candidates = detect_proton();
    candidates.extend(detect_wine());
    candidates
}

/// Creates a symbolic link when the target does not exist yet.
fn link_if_missing(link: &Path, target: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(link) {
        Ok(_) => Ok(()),
        Err(_) => std::os::unix::fs::symlink(target, link),
    }
}

/// Prepares the compatibility data directory for a Proton launch.
///
/// Proton only prepares the prefix (`setup_prefix`) when it starts a game
/// through its `run` mode.  The loader is started with `runinprefix`, which
/// skips that step – therefore the `C:` and the `Z:` drive would be missing
/// and the loader could not reach the game.  The links are created here, the
/// same way Proton creates them for its own prefixes.
pub fn prepare_compat_prefix(compat_data_path: &Path) -> std::io::Result<()> {
    let prefix = compat_data_path.join("pfx");
    fs::create_dir_all(prefix.join("drive_c"))?;
    let devices = prefix.join("dosdevices");
    fs::create_dir_all(&devices)?;
    // The `C:` drive points at the `drive_c` folder of the prefix …
    link_if_missing(&devices.join("c:"), Path::new("../drive_c"))?;
    // … and the `Z:` drive at the root of the file system.
    link_if_missing(&devices.join("z:"), Path::new("/"))?;
    Ok(())
}

/// Returns the directory of the default prefix of a Proton installation.
pub fn default_prefix_dir(runtime: &RuntimeCandidate) -> PathBuf {
    runtime.base_dir.join("files/share/default_pfx")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepts_directories_with_an_executable_proton() {
        let base = std::env::temp_dir().join("sse-proton-test");
        let _ = fs::remove_dir_all(&base);

        let broken = base.join("Proton-Broken");
        fs::create_dir_all(&broken).unwrap();
        fs::write(broken.join("proton"), "#!/bin/sh\n").unwrap();
        assert!(proton_from_dir(&broken, RuntimeSource::Manual).is_none());

        let good = base.join("Proton-Good");
        fs::create_dir_all(&good).unwrap();
        fs::write(good.join("proton"), "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(good.join("proton"), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let candidate =
            proton_from_dir(&good, RuntimeSource::Manual).expect("the runtime was not found");
        assert_eq!(candidate.kind, RuntimeKind::Proton);
        assert!(candidate.usable);
        assert!(candidate.path.ends_with("proton"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn reads_the_version_file() {
        let base = std::env::temp_dir().join("sse-proton-version");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("version"), "9.0-4\n").unwrap();
        assert_eq!(proton_version(&base), "9.0-4");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn reads_the_version_of_a_manifest() {
        let base = std::env::temp_dir().join("sse-proton-manifest");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(
            base.join("compatibilitytool.vdf"),
            "\"compatibilitytools\"\n{\n\t\"compatibilitytool\"\n\t{\n\t\t\"version\" \"8.32\"\n\t}\n}\n",
        )
        .unwrap();
        assert_eq!(proton_version(&base), "8.32");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn prepares_the_drives_of_the_prefix() {
        let base = std::env::temp_dir().join("sse-proton-prefix");
        let _ = fs::remove_dir_all(&base);

        prepare_compat_prefix(&base).unwrap();
        let devices = base.join("pfx/dosdevices");
        assert!(base.join("pfx/drive_c").is_dir());
        assert!(devices.join("c:").exists());
        assert!(devices.join("z:").exists());
        assert_eq!(
            fs::read_link(devices.join("z:")).unwrap(),
            PathBuf::from("/")
        );

        // A second run does not destroy the links.
        prepare_compat_prefix(&base).unwrap();
        assert_eq!(
            fs::read_link(devices.join("z:")).unwrap(),
            PathBuf::from("/")
        );

        let _ = fs::remove_dir_all(&base);
    }
}
