//! The native folder picker.
//!
//! Slint does not ship a file dialog, therefore the desktop of the user is
//! asked for one.  Every mainstream desktop provides a helper that opens the
//! file manager of the session and returns the selected folder:
//!
//! * `zenity` – the helper of GNOME
//! * `yad` – the fork of `zenity` that is used by some distributions
//! * `kdialog` – the helper of KDE
//! * the file chooser of the XDG desktop portal, which is used through
//!   `gdbus` when none of the helpers is installed
//!
//! The helpers are tried in that order.  When none of them is available the
//! picker returns `None` and the interface falls back to its own browser.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A helper that can open a folder chooser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerKind {
    /// The `zenity` helper.
    Zenity,
    /// The `yad` helper.
    Yad,
    /// The `kdialog` helper.
    KDialog,
    /// The file chooser of the XDG desktop portal.
    Portal,
}

impl PickerKind {
    /// The name of the helper.
    pub fn label(self) -> &'static str {
        match self {
            PickerKind::Zenity => "zenity",
            PickerKind::Yad => "yad",
            PickerKind::KDialog => "kdialog",
            PickerKind::Portal => "XDG desktop portal",
        }
    }
}

/// Returns `true` when the program can be found in the search path.
fn has_program(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| {
        let candidate = dir.join(name);
        candidate.is_file() && is_executable(&candidate)
    })
}

/// Returns `true` when the file can be executed.
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

/// Returns the helper that is used for the folder picker.
///
/// The first available helper of the list is returned, `None` means that the
/// desktop does not offer a folder chooser.
pub fn available_picker() -> Option<PickerKind> {
    if has_program("zenity") {
        return Some(PickerKind::Zenity);
    }
    if has_program("yad") {
        return Some(PickerKind::Yad);
    }
    if has_program("kdialog") {
        return Some(PickerKind::KDialog);
    }
    if has_program("gdbus") && std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
        return Some(PickerKind::Portal);
    }
    None
}

/// Normalises the answer of a helper.
///
/// The helpers print the folder with a trailing line break, some of them
/// quote the result and the file manager of the desktop sometimes answers
/// with a URI instead of a path.
fn clean_answer(answer: &str) -> Option<PathBuf> {
    let mut text = answer.trim().to_string();
    if text.is_empty() {
        return None;
    }
    // The helpers sometimes quote the answer.
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        text = text[1..text.len() - 1].to_string();
    }
    if text.starts_with("file://") {
        text = text.trim_start_matches("file://").to_string();
    }
    let path = PathBuf::from(text);
    if path.is_dir() {
        Some(path)
    } else {
        None
    }
}

/// Runs a helper and returns the folder it selected.
fn run_helper(kind: PickerKind, title: &str, start: &Path) -> Option<PathBuf> {
    let output = match kind {
        PickerKind::Zenity => Command::new("zenity")
            .args(["--file-selection", "--directory", "--title", title])
            .arg(format!("--filename={}", start.display()))
            .stdin(Stdio::null())
            .output()
            .ok()?,
        PickerKind::Yad => Command::new("yad")
            .args(["--file-selection", "--directory", "--title", title])
            .arg(format!("--filename={}", start.display()))
            .stdin(Stdio::null())
            .output()
            .ok()?,
        PickerKind::KDialog => Command::new("kdialog")
            .arg("--getexistingdirectory")
            .arg(start)
            .args(["--title", title])
            .stdin(Stdio::null())
            .output()
            .ok()?,
        PickerKind::Portal => return portal_pick(title, start),
    };

    if !output.status.success() {
        // The user closed the dialog without choosing a folder.
        return None;
    }
    clean_answer(&String::from_utf8_lossy(&output.stdout))
}

/// Asks the file chooser of the XDG desktop portal for a folder.
///
/// The portal answers asynchronously: the call returns a request handle and
/// the folder is delivered later by a `Response` signal.  The signal is
/// watched with `gdbus monitor`, which has to run before the request is
/// sent – otherwise the answer could be missed.
fn portal_pick(title: &str, start: &Path) -> Option<PathBuf> {
    let token = format!("sse_{}", std::process::id());

    // The monitor prints every signal of the desktop object.
    let mut monitor = Command::new("gdbus")
        .args([
            "monitor",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let stdout = monitor.stdout.take()?;
    let (sender, receiver) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(stdout);
        for line in reader.lines().map_while(|line| line.ok()) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    // Give the monitor the time to subscribe to the signal.
    std::thread::sleep(std::time::Duration::from_millis(300));

    let options = format!(
        "{{'handle_token': '{token}', 'title': '{}', 'directory': true, 'current_folder': [{{'path': '{}'}}]}}",
        title.replace('\'', "\\'"),
        start.display()
    );

    let request = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.FileChooser.Open",
        ])
        .arg(&options)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !request.status.success() {
        let _ = monitor.kill();
        return None;
    }

    // The answer arrives on the object path of the request, which ends with
    // the token of the request.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(180);
    let mut answer = None;
    while std::time::Instant::now() < deadline {
        let Ok(line) = receiver.recv_timeout(std::time::Duration::from_millis(500)) else {
            continue;
        };
        if !line.contains(&token) || !line.contains("Response") {
            continue;
        }
        answer = parse_portal_answer(&line);
        break;
    }
    let _ = monitor.kill();
    let _ = monitor.wait();
    answer
}

/// Reads the answer of the desktop portal.
///
/// The signal carries a dictionary with the key `uris` and the list of the
/// selected locations.
fn parse_portal_answer(text: &str) -> Option<PathBuf> {
    let marker = "\"uris\"";
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let open = rest.find('[')?;
    let close = rest.find(']')?;
    let list = &rest[open + 1..close];
    let first = list.split(',').next()?.trim().trim_matches('"');
    clean_answer(first)
}

/// Opens the folder chooser of the desktop and returns the chosen folder.
///
/// `None` means that the user cancelled the dialog or that the desktop does
/// not offer a folder chooser at all.
pub fn pick_folder(title: &str, start: &Path) -> Option<PathBuf> {
    let kind = available_picker()?;
    run_helper(kind, title, start)
}

/// Returns the folder that should be used as the starting point of a dialog.
pub fn starting_point(preferred: Option<&Path>) -> PathBuf {
    if let Some(path) = preferred {
        if path.is_dir() {
            return path.to_path_buf();
        }
        if let Some(parent) = path.parent() {
            if parent.is_dir() {
                return parent.to_path_buf();
            }
        }
    }
    crate::core::paths::home_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_the_answer_of_a_helper() {
        let temp = std::env::temp_dir();
        assert_eq!(
            clean_answer(&format!("{}\n", temp.display())),
            Some(temp.clone())
        );
        assert_eq!(
            clean_answer(&format!("\"file://{}\"\n", temp.display())),
            Some(temp.clone())
        );
        assert_eq!(clean_answer("   \n"), None);
        // A folder that does not exist is not a folder.
        assert_eq!(clean_answer("/does-not-exist-at-all\n"), None);
    }

    #[test]
    fn reads_the_answer_of_the_portal() {
        let temp = std::env::temp_dir();
        let answer = format!(
            "{{\"results\": {{\"uris\": [\"file://{}\"]}}}}",
            temp.display()
        );
        assert_eq!(parse_portal_answer(&answer), Some(temp));
        assert_eq!(parse_portal_answer("{}"), None);
    }

    #[test]
    fn the_starting_point_is_a_directory() {
        let home = crate::core::paths::home_dir();
        assert!(starting_point(None).is_dir());
        assert!(starting_point(Some(&home.join("does-not-exist"))).is_dir());
    }
}
