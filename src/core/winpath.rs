//! Translation between Linux paths and the paths the Windows loader sees.
//!
//! Wine and Proton map `Z:` to the Linux filesystem root, therefore every
//! absolute Linux path can be expressed as `Z:\...`.  Paths that live inside a
//! Proton prefix (`.../compatdata/<appid>/pfx/drive_c`) are mapped to `C:\...`
//! instead, which is what the emulated Windows applications expect.

use std::path::{Component, Path, PathBuf};

/// Returns `true` when the value already is a Windows path.
pub fn is_windows_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
        return true;
    }
    value.starts_with("\\\\")
}

/// Converts `/home/user/game.exe` into `Z:\home\user\game.exe`.
pub fn linux_to_windows_path(linux_path: &str) -> String {
    if linux_path.is_empty() {
        return String::new();
    }
    if is_windows_path(linux_path) {
        return linux_path.to_string();
    }
    let normalised = linux_path.replace('/', "\\");
    if normalised.starts_with('\\') {
        format!("Z:{normalised}")
    } else {
        format!("Z:\\{normalised}")
    }
}

/// Converts `Z:\home\user` into `/home/user`.
pub fn windows_to_linux_path(windows_path: &str) -> String {
    if windows_path.is_empty() {
        return String::new();
    }
    if !is_windows_path(windows_path) {
        return windows_path.to_string();
    }
    let mut chars = windows_path.chars();
    chars.next(); // the drive letter
    chars.next(); // the colon
    if chars.next().is_some() {
        chars.next();
    }
    let rest: String = chars.collect();
    format!("/{}", rest.replace('\\', "/"))
}

/// Maps paths in both directions while keeping track of a Windows drive that
/// is backed by a Linux directory (the `drive_c` of a Proton prefix).
#[derive(Clone, Debug, Default)]
pub struct PathMapper {
    /// Linux directory that is exposed as `C:`.
    drive_root: Option<PathBuf>,
}

impl PathMapper {
    /// Creates a mapper.  `drive_root` is the Linux directory that is exposed
    /// as `C:` (for example `<compat>/pfx/drive_c`).
    pub fn new(drive_root: Option<PathBuf>) -> Self {
        Self {
            drive_root: drive_root.map(|root| absolute(&root)),
        }
    }

    /// Converts a Linux path into the path the loader sees.
    pub fn to_windows(&self, linux_path: &str) -> String {
        if linux_path.is_empty() {
            return String::new();
        }
        if is_windows_path(linux_path) {
            return linux_path.to_string();
        }

        let resolved = absolute(Path::new(linux_path));
        if let Some(root) = &self.drive_root {
            if let Ok(relative) = resolved.strip_prefix(root) {
                let mut out = String::from("C:\\");
                for part in relative.components() {
                    if let Component::Normal(name) = part {
                        if out.len() > 3 {
                            out.push('\\');
                        }
                        out.push_str(&name.to_string_lossy());
                    }
                }
                return out;
            }
        }
        linux_to_windows_path(&resolved.to_string_lossy())
    }

    /// Converts a Windows path back into a Linux path.
    pub fn to_linux(&self, windows_path: &str) -> String {
        if windows_path.is_empty() {
            return String::new();
        }
        if !is_windows_path(windows_path) {
            return windows_path.to_string();
        }

        let bytes = windows_path.as_bytes();
        let drive = (bytes[0] as char).to_ascii_uppercase();
        let rest = windows_path[3..].replace('\\', "/");

        if drive == 'C' {
            if let Some(root) = &self.drive_root {
                return root
                    .join(rest.trim_start_matches('/'))
                    .to_string_lossy()
                    .to_string();
            }
        }
        format!("/{rest}")
    }
}

/// Returns the absolute, normalised form of a path (without resolving symlinks).
pub fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return normalise(path);
    }
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    normalise(&base.join(path))
}

/// Removes the `.` and `..` components of a path.
pub fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_linux_paths_to_z_drive() {
        assert_eq!(
            linux_to_windows_path("/home/user/game.exe"),
            "Z:\\home\\user\\game.exe"
        );
        assert_eq!(linux_to_windows_path(""), "");
    }

    #[test]
    fn keeps_windows_paths() {
        assert_eq!(
            linux_to_windows_path("C:\\games\\game.exe"),
            "C:\\games\\game.exe"
        );
        assert!(is_windows_path("D:/games"));
        assert!(!is_windows_path("/home/user"));
    }

    #[test]
    fn maps_the_proton_prefix_to_c_drive() {
        let mapper = PathMapper::new(Some(PathBuf::from("/tmp/compat/pfx/drive_c")));
        assert_eq!(
            mapper.to_windows("/tmp/compat/pfx/drive_c/games/game.exe"),
            "C:\\games\\game.exe"
        );
        assert_eq!(
            mapper.to_windows("/home/user/game.exe"),
            "Z:\\home\\user\\game.exe"
        );
        assert_eq!(
            mapper.to_linux("C:\\games\\game.exe"),
            "/tmp/compat/pfx/drive_c/games/game.exe"
        );
    }
}
