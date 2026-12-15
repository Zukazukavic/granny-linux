//! Discovery of the locally installed Steam games.
//!
//! Knowing the AppID, the install directory and the presence of the original
//! `steam_api.dll` removes most of the manual work: the SmartSteamEmu launcher
//! only needs a target executable and an AppID to do its job.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::paths::home_dir;
use crate::core::vdf::{parse_vdf, vdf_string};

/// A game that is installed in a Steam library.
#[derive(Clone, Debug)]
pub struct SteamGame {
    /// The Steam application id.
    pub app_id: String,
    /// The name of the game.
    pub name: String,
    /// The directory the game is installed in.
    pub install_path: PathBuf,
    /// The library the game belongs to.
    pub library_path: PathBuf,
    /// The executable that starts the game.
    pub exe_path: PathBuf,
    /// Whether an executable was found at all.
    ///
    /// Games that keep their executable in a folder that is not searched are
    /// still listed, so that the path can be entered by hand.
    pub exe_found: bool,
    /// The icon of the game, if there is one.
    pub icon_path: PathBuf,
    /// Whether the original `steam_api.dll` is present.
    pub has_steam_api: bool,
    /// Whether the original `steam_api64.dll` is present.
    pub has_steam_api64: bool,
}

/// Every Steam library and the games that are installed in them.
#[derive(Clone, Debug)]
pub struct SteamLibrary {
    /// The root of the Steam installation.
    pub steam_root: PathBuf,
    /// Every library folder.
    pub libraries: Vec<PathBuf>,
    /// The installed games.
    pub games: Vec<SteamGame>,
}

/// Reads a file, ignoring the errors.
fn read_file_safe(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// Locates the Steam installation directory.
pub fn find_steam_root() -> Option<PathBuf> {
    let home = home_dir();
    let candidates = [
        home.join(".steam/root"),
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/data/Steam"),
        PathBuf::from("/usr/share/steam"),
        PathBuf::from("/usr/local/share/steam"),
    ];
    candidates.into_iter().find(|candidate| {
        candidate.join("steamapps").is_dir() || candidate.join("userdata").is_dir()
    })
}

/// Extracts the library folders from `libraryfolders.vdf`.
pub fn read_library_folders(steam_root: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![steam_root.to_path_buf()];
    let vdf_path = steam_root.join("steamapps/libraryfolders.vdf");
    let Some(content) = read_file_safe(&vdf_path) else {
        return libraries;
    };

    let parsed = parse_vdf(&content);
    let Some(root) = parsed
        .get("libraryfolders")
        .and_then(|value| value.as_object())
    else {
        return libraries;
    };

    let mut entries: Vec<String> = Vec::new();
    // The legacy layout: "0" { "path" "..." }
    for value in root.values() {
        if let Some(object) = value.as_object() {
            let path = vdf_string(object, &["path"]);
            if !path.is_empty() {
                entries.push(path);
            }
        }
    }
    // The new layout: "paths" { "0" { "path" "..." } }
    if let Some(paths) = root.get("paths").and_then(|value| value.as_object()) {
        for value in paths.values() {
            if let Some(object) = value.as_object() {
                let path = vdf_string(object, &["path"]);
                if !path.is_empty() {
                    entries.push(path);
                }
            }
        }
    }

    for entry in entries {
        let resolved = PathBuf::from(entry);
        let resolved = if resolved.is_absolute() {
            resolved
        } else {
            steam_root.join(resolved)
        };
        if !libraries.contains(&resolved) {
            libraries.push(resolved);
        }
    }
    libraries
}

/// Executables that are never the game itself.
const IGNORED_EXECUTABLES: &[&str] = &[
    "crashreportclient",
    "crashhandler",
    "unins",
    "uninstall",
    "steam_api",
    "steamclient",
    "gameoverlayui",
    "steamworks",
    "easyanticheat",
    "battleye",
    "eaclauncher",
    "bootstrapper",
    "launcher",
    "updater",
    "config",
    "setup",
    "install",
];

/// Folders that never contain the game itself.
const IGNORED_FOLDERS: &[&str] = &[
    "redist",
    "_commonredist",
    "directx",
    "dotnet",
    "vcredist",
    "installers",
    "uninstallers",
    "prereq",
    "support",
    "easyanticheat",
    "battleye",
    "eac",
];

/// How deep the search for the executable of a game goes.
const MAX_SEARCH_DEPTH: usize = 3;

/// The highest number of executables that are collected for one game.
const MAX_EXECUTABLES: usize = 64;

/// Removes the characters that are not part of a name.
fn normalise_name(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Collects the executables of a folder and of its subfolders.
///
/// Many games keep their executable in a subfolder (`Binaries/Win64`), which
/// is why the whole tree is searched.
fn collect_executables(folder: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_SEARCH_DEPTH || out.len() >= MAX_EXECUTABLES {
        return;
    }
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    children.sort();

    for path in children {
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if IGNORED_FOLDERS.contains(&name.as_str()) {
                continue;
            }
            collect_executables(&path, depth + 1, out);
        } else if metadata.is_file() {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.to_lowercase().ends_with(".exe") {
                out.push(path);
            }
        }
    }
}

/// Returns `true` when the executable is one of the helper programs.
fn is_ignored_executable(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let base = name.trim_end_matches(".exe");
    IGNORED_EXECUTABLES
        .iter()
        .any(|ignored| base == *ignored || base.ends_with(ignored))
}

/// Picks the executable that starts the game.
///
/// The executable whose name is the name of the game is preferred, then the
/// one in the root of the installation folder, then the first one that was
/// found.
fn pick_executable(folder: &Path, game_name: &str) -> Option<PathBuf> {
    let mut executables = Vec::new();
    collect_executables(folder, 0, &mut executables);
    if executables.is_empty() {
        return None;
    }

    let preferred: Vec<&PathBuf> = executables
        .iter()
        .filter(|path| !is_ignored_executable(path))
        .collect();
    let pool: Vec<&PathBuf> = if preferred.is_empty() {
        executables.iter().collect()
    } else {
        preferred
    };

    let wanted = normalise_name(game_name);
    let folder_name = folder
        .file_name()
        .map(|name| normalise_name(&name.to_string_lossy()))
        .unwrap_or_default();

    // The executable that is named like the game is the best candidate.
    if !wanted.is_empty() {
        if let Some(found) = pool.iter().find(|path| {
            let stem = path
                .file_stem()
                .map(|stem| normalise_name(&stem.to_string_lossy()))
                .unwrap_or_default();
            stem == wanted
        }) {
            return Some(found.to_path_buf());
        }
    }

    // Then the executable of the root of the installation folder.
    if let Some(found) = pool.iter().find(|path| {
        path.parent() == Some(folder)
            && path
                .file_stem()
                .map(|stem| normalise_name(&stem.to_string_lossy()))
                .unwrap_or_default()
                == folder_name
    }) {
        return Some(found.to_path_buf());
    }

    // Then the first executable of the root of the installation folder.
    if let Some(found) = pool.iter().find(|path| path.parent() == Some(folder)) {
        return Some(found.to_path_buf());
    }

    Some(pool[0].to_path_buf())
}

/// Looks for the icon of the game in the library cache.
fn find_icon(library: &Path, app_id: &str) -> PathBuf {
    let cache = library.join("steamapps/appcache/librarycache");
    for candidate in [
        format!("{app_id}_icon.jpg"),
        format!("{app_id}_iconv2.jpg"),
        format!("{app_id}_logo.png"),
        format!("{app_id}_icon.png"),
    ] {
        let full = cache.join(candidate);
        if full.is_file() {
            return full;
        }
    }
    PathBuf::new()
}

/// Reads the app manifests of a library and returns the installed games.
pub fn read_library_games(library: &Path) -> Vec<SteamGame> {
    let steamapps = library.join("steamapps");
    let Ok(entries) = fs::read_dir(&steamapps) else {
        return Vec::new();
    };

    let mut manifests: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().starts_with("appmanifest_"))
                .unwrap_or(false)
        })
        .collect();
    manifests.sort();

    let mut games: Vec<SteamGame> = Vec::new();
    for manifest in manifests {
        let Some(content) = read_file_safe(&manifest) else {
            continue;
        };
        let parsed = parse_vdf(&content);
        let Some(state) = parsed.get("AppState").and_then(|value| value.as_object()) else {
            continue;
        };
        let app_id = vdf_string(state, &["appid"]);
        if app_id.is_empty() {
            continue;
        }

        let name = {
            let value = vdf_string(state, &["name"]);
            if value.is_empty() {
                format!("App {app_id}")
            } else {
                value
            }
        };
        let install_dir = vdf_string(state, &["installdir"]);
        if install_dir.is_empty() {
            continue;
        }
        let install_path = steamapps.join("common").join(&install_dir);
        if !install_path.is_dir() {
            continue;
        }

        // A game whose executable was not found is still listed – the path can
        // be entered by hand in the library.
        let (exe_path, exe_found) = match pick_executable(&install_path, &name) {
            Some(path) => (path, true),
            None => (install_path.clone(), false),
        };

        games.push(SteamGame {
            app_id: app_id.clone(),
            name,
            install_path: install_path.clone(),
            library_path: library.to_path_buf(),
            exe_path,
            exe_found,
            icon_path: find_icon(library, &app_id),
            has_steam_api: install_path.join("steam_api.dll").is_file(),
            has_steam_api64: install_path.join("steam_api64.dll").is_file(),
        });
    }

    games
}

/// Collects every Steam library and the games installed in them.
pub fn scan_steam(steam_root: Option<&Path>) -> Option<SteamLibrary> {
    let root = match steam_root {
        Some(root) => root.to_path_buf(),
        None => find_steam_root()?,
    };

    let libraries = read_library_folders(&root);
    let mut games: Vec<SteamGame> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();

    for library in &libraries {
        for game in read_library_games(library) {
            if !seen.insert(game.app_id.clone()) {
                continue;
            }
            games.push(game);
        }
    }

    games.sort_by_key(|game| game.name.to_lowercase());

    Some(SteamLibrary {
        steam_root: root,
        libraries,
        games,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_library_folders() {
        let base = std::env::temp_dir().join("sse-steam-library");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("steamapps")).unwrap();
        fs::write(
            base.join("steamapps/libraryfolders.vdf"),
            "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"/mnt/games/SteamLibrary\"\n\t}\n}\n",
        )
        .unwrap();

        let libraries = read_library_folders(&base);
        assert_eq!(libraries.len(), 2);
        assert_eq!(libraries[0], base);
        assert_eq!(libraries[1], PathBuf::from("/mnt/games/SteamLibrary"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn reads_the_installed_games() {
        let base = std::env::temp_dir().join("sse-steam-games");
        let _ = fs::remove_dir_all(&base);
        let game_dir = base.join("steamapps/common/Portal 2");
        fs::create_dir_all(&game_dir).unwrap();
        fs::write(game_dir.join("portal2.exe"), b"MZ").unwrap();
        fs::write(game_dir.join("steam_api.dll"), b"MZ").unwrap();
        fs::write(
            base.join("steamapps/appmanifest_620.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"620\"\n\t\"name\"\t\t\"Portal 2\"\n\t\"installdir\"\t\t\"Portal 2\"\n}\n",
        )
        .unwrap();

        let games = read_library_games(&base);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].app_id, "620");
        assert_eq!(games[0].name, "Portal 2");
        assert!(games[0].has_steam_api);
        assert!(games[0].exe_found);
        assert!(games[0].exe_path.ends_with("portal2.exe"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn finds_the_executable_in_a_subfolder() {
        let base = std::env::temp_dir().join("sse-steam-subfolder");
        let _ = fs::remove_dir_all(&base);
        let game_dir = base.join("steamapps/common/Some Game");
        let binary_dir = game_dir.join("Binaries/Win64");
        fs::create_dir_all(&binary_dir).unwrap();
        fs::write(binary_dir.join("SomeGame.exe"), b"MZ").unwrap();
        fs::write(game_dir.join("unins000.exe"), b"MZ").unwrap();

        let found = pick_executable(&game_dir, "Some Game").expect("no executable found");
        assert!(found.ends_with("SomeGame.exe"), "{found:?}");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn keeps_games_without_an_executable() {
        let base = std::env::temp_dir().join("sse-steam-without-exe");
        let _ = fs::remove_dir_all(&base);
        let game_dir = base.join("steamapps/common/Empty Game");
        fs::create_dir_all(&game_dir).unwrap();
        fs::write(
            base.join("steamapps/appmanifest_1.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"1\"\n\t\"name\"\t\t\"Empty Game\"\n\t\"installdir\"\t\t\"Empty Game\"\n}\n",
        )
        .unwrap();

        let games = read_library_games(&base);
        assert_eq!(games.len(), 1);
        assert!(!games[0].exe_found);
        assert_eq!(games[0].exe_path, game_dir);

        let _ = fs::remove_dir_all(&base);
    }
}
