//! SmartSteamEmu – the native Linux launcher.
//!
//! The application drives the Windows binaries of SmartSteamEmu through Proton
//! or Wine: it manages the configuration (`config.xml`), the game library, the
//! runtime selection and the launch itself.

mod core;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Duration;

use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::core::defaults::{
    as_dlcs, as_flag, as_list, as_number, as_text, default_game_entry, ConfigValue, DlcEntry,
    FieldDesc, GameEntry, GAME_FIELDS, GLOBAL_FIELDS,
};
use crate::core::persist::AppSettings;
use crate::core::proton::RuntimeKind;
use crate::core::store::AppStore;

slint::include_modules!();

/// The kind of a setting that is shown in the generic settings editor.
const KIND_BOOL: u8 = 0;
/// A whole number.
const KIND_INT: u8 = 1;
/// A free text.
const KIND_TEXT: u8 = 2;
/// A tri-state (inherit / off / on).
const KIND_TRI: u8 = 3;
/// A fixed list of options.
const KIND_CHOICE: u8 = 4;
/// A list of strings that is edited as a comma separated text.
const KIND_LIST: u8 = 5;
/// The list of the DLCs of a game.
const KIND_DLC: u8 = 6;

/// The labels of the tri-state setting.
const TRI_INHERIT: &str = "Inherit";
const TRI_OFF: &str = "Off";
const TRI_ON: &str = "On";

/// The description of a setting in the user interface.
struct UiFieldDesc {
    key: &'static str,
    label: &'static str,
    kind: u8,
    options: &'static [&'static str],
    help: &'static str,
}

impl UiFieldDesc {
    /// Creates a description.
    fn new(
        key: &'static str,
        label: &'static str,
        kind: u8,
        options: &'static [&'static str],
        help: &'static str,
    ) -> Self {
        Self {
            key,
            label,
            kind,
            options,
            help,
        }
    }
}

/// Converts the description of the core into the description of the interface.
fn ui_desc(desc: &FieldDesc) -> UiFieldDesc {
    UiFieldDesc::new(
        desc.key,
        desc.label,
        desc.kind.as_code() as u8,
        desc.options,
        desc.help,
    )
}

/// The additional settings of a game.
fn extra_game_fields() -> Vec<UiFieldDesc> {
    vec![
        UiFieldDesc::new(
            "BroadcastAddress",
            "Broadcast address",
            KIND_LIST,
            &[],
            "The addresses the broadcasts are sent to, separated by a comma",
        ),
        UiFieldDesc::new(
            "DlcList",
            "DLC",
            KIND_DLC,
            &[],
            "The DLCs of the game as \"id=name\", separated by a semicolon. A leading minus disables the DLC.",
        ),
        UiFieldDesc::new(
            "DirectPatchList",
            "Direct patches",
            KIND_LIST,
            &[],
            "The direct patches of the game, separated by a comma",
        ),
    ]
}

/// The state of the user interface.
struct UiState {
    store: AppStore,
    global_draft: BTreeMap<String, String>,
    game_draft: BTreeMap<String, String>,
    search: String,
    api_cache: BTreeMap<String, String>,
    folder_rx: Receiver<FolderResult>,
    folder_tx: Sender<FolderResult>,
}

/// The answer of the folder picker.
struct FolderResult {
    /// The setting the folder belongs to.
    key: String,
    /// The folder the user chose.
    path: Option<PathBuf>,
}

/// The settings a folder can be chosen for.
const FOLDER_SETTINGS: &[(&str, &str)] = &[
    ("sseFolder", "Choose the SmartSteamEmu folder"),
    (
        "compatDataPath",
        "Choose the Proton compatibility data folder",
    ),
    ("configPath", "Choose the folder of config.xml"),
];

/// Returns the raw value of a setting.
fn raw_value(value: Option<&ConfigValue>, kind: u8) -> String {
    match kind {
        KIND_BOOL => as_flag(value).to_string(),
        KIND_INT => as_number(value).to_string(),
        KIND_TEXT => as_text(value),
        KIND_TRI => as_number(value).to_string(),
        KIND_LIST => as_list(value).join(", "),
        KIND_DLC => {
            let dlcs = as_dlcs(value);
            let text: Vec<String> = dlcs
                .iter()
                .map(|dlc| {
                    let prefix = if dlc.disabled { "-" } else { "" };
                    format!("{prefix}{}={}", dlc.dlc_id, dlc.dlc_name)
                })
                .collect();
            text.join("; ")
        }
        _ => as_text(value),
    }
}

/// Returns the text that is shown for a setting.
fn display_value(kind: u8, raw: &str) -> String {
    match kind {
        KIND_TRI => match raw {
            "-1" => TRI_INHERIT.to_string(),
            "0" => TRI_OFF.to_string(),
            _ => TRI_ON.to_string(),
        },
        _ => raw.to_string(),
    }
}

/// Converts the value of the interface back into a configuration value.
fn config_value(kind: u8, raw: &str) -> ConfigValue {
    match kind {
        KIND_BOOL => ConfigValue::Flag(raw == "true" || raw == "1"),
        KIND_INT => ConfigValue::Number(raw.trim().parse().unwrap_or(0)),
        KIND_TEXT => ConfigValue::Text(raw.to_string()),
        KIND_TRI => ConfigValue::Number(raw.trim().parse().unwrap_or(0)),
        KIND_LIST => ConfigValue::List(
            raw.split(',')
                .map(|entry| entry.trim().to_string())
                .filter(|entry| !entry.is_empty())
                .collect(),
        ),
        KIND_DLC => {
            let mut dlcs: Vec<DlcEntry> = Vec::new();
            for entry in raw.split(';') {
                let entry = entry.trim();
                if entry.is_empty() {
                    continue;
                }
                let (disabled, entry) = match entry.strip_prefix('-') {
                    Some(rest) => (true, rest),
                    None => (false, entry),
                };
                let (id, name) = match entry.split_once('=') {
                    Some((id, name)) => (id.trim().to_string(), name.trim().to_string()),
                    None => (entry.to_string(), entry.to_string()),
                };
                dlcs.push(DlcEntry {
                    dlc_id: id,
                    dlc_name: name,
                    disabled,
                });
            }
            ConfigValue::Dlcs(dlcs)
        }
        _ => ConfigValue::Text(raw.to_string()),
    }
}

/// Builds the model of the settings editor.
fn build_fields(descs: &[UiFieldDesc], values: &BTreeMap<String, String>) -> Vec<SettingField> {
    descs
        .iter()
        .map(|desc| {
            let raw = values.get(desc.key).cloned().unwrap_or_default();
            let options: Vec<SharedString> = match desc.kind {
                KIND_TRI => vec![TRI_INHERIT.into(), TRI_OFF.into(), TRI_ON.into()],
                _ => desc.options.iter().map(|option| (*option).into()).collect(),
            };
            SettingField {
                key: desc.key.into(),
                label: desc.label.into(),
                kind: desc.kind as i32,
                value: raw.clone().into(),
                display: display_value(desc.kind, &raw).into(),
                options: ModelRc::new(VecModel::from(options)),
                help: desc.help.into(),
            }
        })
        .collect()
}

/// The descriptions of the global settings.
fn global_descs() -> Vec<UiFieldDesc> {
    GLOBAL_FIELDS.iter().map(ui_desc).collect()
}

/// The descriptions of the settings of a game.
fn game_descs() -> Vec<UiFieldDesc> {
    let mut descs: Vec<UiFieldDesc> = GAME_FIELDS.iter().map(ui_desc).collect();
    descs.extend(extra_game_fields());
    descs
}

/// Fills the draft of the global settings with the values of the configuration.
fn load_global_draft(config: &BTreeMap<String, ConfigValue>) -> BTreeMap<String, String> {
    let mut draft = BTreeMap::new();
    for desc in global_descs() {
        let raw = raw_value(config.get(desc.key), desc.kind);
        draft.insert(desc.key.to_string(), raw);
    }
    draft
}

/// Fills the draft of a game with the values of the game.
fn load_game_draft(game: &GameEntry) -> BTreeMap<String, String> {
    let mut draft = BTreeMap::new();
    for desc in game_descs() {
        let raw = raw_value(game.get(desc.key), desc.kind);
        draft.insert(desc.key.to_string(), raw);
    }
    draft
}

/// The index of a game in the library.
///
/// The library is sorted, therefore the position of a game is not the
/// position of its entry in the configuration file.
fn index_of_game(state: &UiState, game: &GameEntry) -> i32 {
    let name = as_text(game.get("GameName"));
    let app_id = as_number(game.get("AppId"));
    state
        .store
        .games()
        .iter()
        .position(|entry| {
            as_text(entry.get("GameName")) == name && as_number(entry.get("AppId")) == app_id
        })
        .map(|index| index as i32)
        .unwrap_or(-1)
}

/// The `steam_api.dll` that belongs to an executable.
fn steam_api_of(executable: &str) -> Option<PathBuf> {
    if executable.is_empty() {
        return None;
    }
    let path = Path::new(executable);
    let folder = path.parent()?;
    let candidate = folder.join("steam_api.dll");
    if candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

/// The state of the `steam_api.dll` of a game.
///
/// The signature of the file is expensive to compute, therefore the result is
/// kept for every path that was already checked.
fn api_status(state: &mut UiState, path: &str) -> String {
    if let Some(cached) = state.api_cache.get(path) {
        return cached.clone();
    }
    let status = match steam_api_of(path) {
        Some(file) => {
            let result = crate::core::authenticode::verify_steam_api(&file);
            if result.signed {
                "signed by Valve".to_string()
            } else {
                result.summary()
            }
        }
        None => "no steam_api.dll found".to_string(),
    };
    state.api_cache.insert(path.to_string(), status.clone());
    status
}

/// Pushes the game library into the interface.
///
/// The list can be filtered by a search term – the position of a game in the
/// model is therefore not the position of the game in the library, which is
/// why every entry remembers its own index.
fn refresh_library(window: &MainWindow, state: &mut UiState) {
    let selected = window.get_selected_game();
    let search = state.search.trim().to_lowercase();
    let library = state.store.games();
    let games: Vec<GameItem> = library
        .iter()
        .enumerate()
        .filter(|(_, game)| {
            if search.is_empty() {
                return true;
            }
            let name = as_text(game.get("GameName")).to_lowercase();
            let app_id = as_number(game.get("AppId")).to_string();
            name.contains(&search) || app_id.contains(&search)
        })
        .map(|(index, game)| {
            let name = as_text(game.get("GameName"));
            let appid = as_number(game.get("AppId")).to_string();
            let path = as_text(game.get("Path"));
            let category = as_text(game.get("Category"));
            let api = api_status(state, &path);
            GameItem {
                name: if name.is_empty() {
                    "Unnamed game".into()
                } else {
                    name.into()
                },
                appid: appid.into(),
                path: path.into(),
                category: category.into(),
                apistatus: api.into(),
                apisigned: false,
                selected: index as i32 == selected,
                index: index as i32,
            }
        })
        .collect();
    window.set_games(ModelRc::new(VecModel::from(games)));
}

/// Pushes the settings of the selected game into the interface.
fn refresh_game_fields(window: &MainWindow, state: &mut UiState) {
    let fields = build_fields(&game_descs(), &state.game_draft);
    window.set_game_fields(ModelRc::new(VecModel::from(fields)));
}

/// Pushes the global settings into the interface.
fn refresh_global_fields(window: &MainWindow, state: &mut UiState) {
    let fields = build_fields(&global_descs(), &state.global_draft);
    window.set_global_fields(ModelRc::new(VecModel::from(fields)));
}

/// Pushes the discovered runtimes into the interface.
fn refresh_runtimes(window: &MainWindow, state: &mut UiState) {
    let selected = state
        .store
        .settings()
        .runtime
        .proton_path
        .clone()
        .or_else(|| state.store.settings().runtime.wine_path.clone());
    let runtimes: Vec<RuntimeItem> = state
        .store
        .runtimes()
        .iter()
        .map(|runtime| RuntimeItem {
            label: runtime.label.clone().into(),
            detail: runtime.detail.clone().into(),
            version: runtime.version.clone().into(),
            source: runtime.source.label().into(),
            kind: runtime.kind.label().into(),
            path: runtime.path.display().to_string().into(),
            selected: Some(runtime.path.display().to_string()) == selected,
        })
        .collect();
    window.set_runtimes(ModelRc::new(VecModel::from(runtimes)));
}

/// Pushes the installed Steam games into the interface.
fn refresh_steam(window: &MainWindow, state: &mut UiState) {
    let games: Vec<SteamItem> = match state.store.steam() {
        Some(library) => library
            .games
            .iter()
            .map(|game| SteamItem {
                name: game.name.clone().into(),
                appid: game.app_id.clone().into(),
                path: game.exe_path.display().to_string().into(),
                hasapi: game.has_steam_api || game.has_steam_api64,
                imported: false,
                found: game.exe_found,
            })
            .collect(),
        None => Vec::new(),
    };
    window.set_steam_games(ModelRc::new(VecModel::from(games)));
}

/// Pushes the log and the status line into the interface.
fn refresh_log(window: &MainWindow, state: &mut UiState) {
    let lines = state.store.log_lines().join("\n");
    window.set_log_text(lines.into());
    let mut status = state
        .store
        .log_lines()
        .last()
        .cloned()
        .unwrap_or_else(|| "Ready".to_string());
    let running = state.store.running_count();
    if running > 0 {
        status = format!("{status} · {running} game(s) running");
    }
    window.set_status_text(status.into());
    window.set_running(running as i32);
}

/// Pushes the payload information into the interface.
fn refresh_payload(window: &MainWindow, state: &mut UiState) {
    let payload = state.store.payload();
    let text = if payload.complete {
        format!("SmartSteamEmu ready ({})", payload.source.label())
    } else {
        "SmartSteamEmu missing".to_string()
    };
    window.set_payload_text(text.into());
    window.set_payload_detail(payload.folder.display().to_string().into());
    window.set_payload_ok(payload.complete);
}

/// Pushes the runtime settings into the interface.
fn refresh_runtime_settings(window: &MainWindow, state: &mut UiState) {
    let settings = state.store.settings();
    window.set_runtime_kind(settings.runtime.kind.clone().into());
    window.set_wine_dll_overrides(settings.runtime.wine_dll_overrides.clone().into());
    window.set_custom_command(settings.runtime.custom_command.clone().into());
    window.set_compat_data_path(
        settings
            .runtime
            .compat_data_path
            .clone()
            .unwrap_or_default()
            .into(),
    );
    window.set_sse_folder(settings.sse_folder.clone().unwrap_or_default().into());
    window.set_config_path(state.store.config_path().display().to_string().into());
    window.set_steam_root(
        state
            .store
            .steam()
            .map(|library| library.steam_root.display().to_string())
            .unwrap_or_default()
            .into(),
    );
}

/// Pushes everything into the interface.
fn refresh_all(window: &MainWindow, state: &mut UiState) {
    refresh_library(window, state);
    refresh_game_fields(window, state);
    refresh_global_fields(window, state);
    refresh_runtimes(window, state);
    refresh_steam(window, state);
    refresh_runtime_settings(window, state);
    refresh_payload(window, state);
    refresh_log(window, state);
}

/// The game that is currently selected.
fn current_game(state: &UiState, index: i32) -> Option<GameEntry> {
    if index < 0 {
        return None;
    }
    state.store.games().get(index as usize).cloned()
}

/// Applies the draft of a game to the game and stores it.
fn save_game(state: &mut UiState, index: i32) {
    let Some(mut game) = current_game(state, index) else {
        return;
    };
    for desc in game_descs() {
        let raw = state.game_draft.get(desc.key).cloned().unwrap_or_default();
        game.insert(desc.key.to_string(), config_value(desc.kind, &raw));
    }
    state.store.upsert_game(game);
    state.store.log("The game was saved.");
}

/// Applies the draft of the global settings and stores them.
fn save_global(state: &mut UiState) {
    let mut config = state.store.config().clone();
    for desc in global_descs() {
        let raw = state
            .global_draft
            .get(desc.key)
            .cloned()
            .unwrap_or_default();
        config.insert(desc.key.to_string(), config_value(desc.kind, &raw));
    }
    state.store.save_config(config);
    state.store.log("The global settings were saved.");
}

/// Returns the folder that holds the SmartSteamEmu binaries of the bundle.
fn bundled_payload_folder() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("SSE_PAYLOAD_DIR") {
        let path = PathBuf::from(dir);
        if path.is_dir() {
            return Some(path);
        }
    }
    if let Some(appdir) = std::env::var_os("APPDIR") {
        let path =
            PathBuf::from(appdir).join("usr/share/smartsteamemu-linux/resources/smartsteamemu");
        if path.is_dir() {
            return Some(path);
        }
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let candidates = [
        dir.join("resources/smartsteamemu"),
        dir.join("../share/smartsteamemu-linux/resources/smartsteamemu"),
        dir.join("../../resources/smartsteamemu"),
    ];
    candidates.into_iter().find(|candidate| candidate.is_dir())
}

/// The folder a dialog of the given setting starts in.
fn folder_start_point(state: &UiState, key: &str) -> PathBuf {
    let settings = state.store.settings();
    let preferred = match key {
        "sseFolder" => settings.sse_folder.as_ref().map(PathBuf::from),
        "compatDataPath" => settings
            .runtime
            .compat_data_path
            .as_ref()
            .map(PathBuf::from),
        "configPath" => settings.config_path.as_ref().map(PathBuf::from),
        _ => None,
    };
    crate::core::dialog::starting_point(preferred.as_deref())
}

/// Opens the folder picker of the desktop in the background.
///
/// The dialog of the desktop blocks until the user made a choice, therefore
/// it must not run in the thread of the interface.
fn open_folder_picker(state: &UiState, key: &str) {
    let Some((_, title)) = FOLDER_SETTINGS.iter().find(|(name, _)| *name == key) else {
        return;
    };
    let title = (*title).to_string();
    let start = folder_start_point(state, key);
    let key = key.to_string();
    let sender = state.folder_tx.clone();
    std::thread::spawn(move || {
        let path = crate::core::dialog::pick_folder(&title, &start);
        let _ = sender.send(FolderResult { key, path });
    });
}

/// Stores the folder the user chose.
fn apply_folder(state: &mut UiState, key: &str, path: &str) {
    let mut settings: AppSettings = state.store.settings().clone();
    match key {
        "sseFolder" => settings.sse_folder = Some(path.to_string()),
        "compatDataPath" => settings.runtime.compat_data_path = Some(path.to_string()),
        "configPath" => settings.config_path = Some(path.to_string()),
        _ => return,
    }
    state.store.save_settings(settings);
}

/// Collects the answers of the folder picker.
fn collect_folder_results(state: &mut UiState) -> bool {
    let mut changed = false;
    loop {
        match state.folder_rx.try_recv() {
            Ok(result) => {
                match result.path {
                    Some(path) => {
                        let text = path.display().to_string();
                        apply_folder(state, &result.key, &text);
                        state
                            .store
                            .log(format!("The folder {text} was chosen for {}.", result.key));
                    }
                    None => {
                        state
                            .store
                            .log(format!("The folder dialog of {} was closed.", result.key));
                    }
                }
                changed = true;
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => break,
        }
    }
    changed
}

fn main() -> Result<(), slint::PlatformError> {
    let mut store = AppStore::new(bundled_payload_folder());
    store.init();

    // The channel of the folder picker connects the dialog of the desktop
    // with the interface.
    let (folder_tx, folder_rx) = mpsc::channel();
    let state = Rc::new(RefCell::new(UiState {
        store,
        global_draft: BTreeMap::new(),
        game_draft: BTreeMap::new(),
        search: String::new(),
        api_cache: BTreeMap::new(),
        folder_rx,
        folder_tx,
    }));

    // The drafts start with the values that are stored on the disk.
    {
        let mut guard = state.borrow_mut();
        guard.global_draft = load_global_draft(guard.store.config());
        guard.game_draft = load_game_draft(&default_game_entry());
    }

    let window = match MainWindow::new() {
        Ok(window) => window,
        Err(error) => {
            // Without a window there is nothing the user can do – therefore
            // the reason is written to the terminal and to the log.
            let message = format!("The interface could not be opened: {error}");
            eprintln!("{message}");
            state.borrow_mut().store.log(&message);
            state.borrow_mut().store.log(
                "Check that a graphical session is running and that the libraries of the \
                 windowing system (libxkbcommon-x11, libwayland-client) are installed.",
            );
            return Err(error);
        }
    };
    {
        let weak = window.as_weak();

        window.on_select_game({
            let state = state.clone();
            let weak = weak.clone();
            move |index| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                window.set_selected_game(index);
                if let Some(game) = current_game(&guard, index) {
                    guard.game_draft = load_game_draft(&game);
                }
                refresh_game_fields(&window, &mut guard);
                refresh_library(&window, &mut guard);
            }
        });

        window.on_add_game({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let mut game = default_game_entry();
                game.insert("GameName".into(), ConfigValue::Text("New game".into()));
                guard.store.upsert_game(game.clone());
                guard.game_draft = load_game_draft(&game);
                window.set_selected_game(index_of_game(&guard, &game));
                refresh_library(&window, &mut guard);
                refresh_game_fields(&window, &mut guard);
                refresh_log(&window, &mut guard);
            }
        });

        window.on_remove_game({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let index = window.get_selected_game();
                if let Some(game) = current_game(&guard, index) {
                    guard.store.remove_game(&game);
                }
                guard.game_draft = load_game_draft(&default_game_entry());
                window.set_selected_game(-1);
                refresh_library(&window, &mut guard);
                refresh_game_fields(&window, &mut guard);
                refresh_log(&window, &mut guard);
            }
        });

        window.on_save_game({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                save_game(&mut guard, window.get_selected_game());
                refresh_library(&window, &mut guard);
                refresh_log(&window, &mut guard);
            }
        });

        window.on_import_steam({
            let state = state.clone();
            let weak = weak.clone();
            move |index| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let Some(library) = guard.store.steam() else {
                    return;
                };
                let Some(game) = library.games.get(index as usize) else {
                    return;
                };
                let name = game.name.clone();
                let app_id = game.app_id.clone();
                let exe = game.exe_path.display().to_string();
                let folder = game
                    .exe_path
                    .parent()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default();

                let mut entry = default_game_entry();
                entry.insert("GameName".into(), ConfigValue::Text(name));
                entry.insert(
                    "AppId".into(),
                    ConfigValue::Number(app_id.parse().unwrap_or(0)),
                );
                entry.insert("Path".into(), ConfigValue::Text(exe));
                entry.insert("StartIn".into(), ConfigValue::Text(folder));
                guard.store.upsert_game(entry.clone());
                guard.game_draft = load_game_draft(&entry);
                window.set_selected_game(index_of_game(&guard, &entry));
                refresh_library(&window, &mut guard);
                refresh_game_fields(&window, &mut guard);
                refresh_log(&window, &mut guard);
            }
        });

        window.on_refresh_all({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                guard.store.refresh();
                refresh_all(&window, &mut guard);
            }
        });

        window.on_launch({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let index = window.get_selected_game();
                let Some(mut game) = current_game(&guard, index) else {
                    guard.store.log("Select a game first.");
                    refresh_log(&window, &mut guard);
                    return;
                };
                for desc in game_descs() {
                    let raw = guard.game_draft.get(desc.key).cloned().unwrap_or_default();
                    game.insert(desc.key.to_string(), config_value(desc.kind, &raw));
                }
                let result = guard.store.launch(&game, "", false);
                if result.ok {
                    guard.store.log("The game was started.");
                } else {
                    guard
                        .store
                        .log(format!("The game was not started: {}", result.message));
                }
                refresh_log(&window, &mut guard);
            }
        });

        window.on_launch_without_emu({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let index = window.get_selected_game();
                let Some(mut game) = current_game(&guard, index) else {
                    guard.store.log("Select a game first.");
                    refresh_log(&window, &mut guard);
                    return;
                };
                for desc in game_descs() {
                    let raw = guard.game_draft.get(desc.key).cloned().unwrap_or_default();
                    game.insert(desc.key.to_string(), config_value(desc.kind, &raw));
                }
                let result = guard.store.launch(&game, "", true);
                if result.ok {
                    guard
                        .store
                        .log("The game was started without the emulator.");
                } else {
                    guard
                        .store
                        .log(format!("The game was not started: {}", result.message));
                }
                refresh_log(&window, &mut guard);
            }
        });

        window.on_stop_all({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                guard.store.stop_all();
                guard.store.log("All running games were stopped.");
                refresh_log(&window, &mut guard);
            }
        });

        window.on_save_global({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                save_global(&mut guard);
                refresh_log(&window, &mut guard);
            }
        });

        window.on_clear_log({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                guard.store.clear_log();
                refresh_log(&window, &mut guard);
            }
        });

        window.on_save_log({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                match guard.store.save_log() {
                    Ok(path) => guard
                        .store
                        .log(format!("The log was written to {}.", path.display())),
                    Err(error) => guard
                        .store
                        .log(format!("The log could not be saved: {error}")),
                }
                refresh_log(&window, &mut guard);
            }
        });

        window.on_open_log_folder({
            let state = state.clone();
            let weak = weak.clone();
            move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let folder = guard.store.log_dir().to_path_buf();
                match std::process::Command::new("xdg-open")
                    .arg(&folder)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                {
                    Ok(_) => guard
                        .store
                        .log(format!("The log folder {} was opened.", folder.display())),
                    Err(error) => guard
                        .store
                        .log(format!("The log folder could not be opened: {error}")),
                }
                refresh_log(&window, &mut guard);
            }
        });

        window.on_pick_folder({
            let state = state.clone();
            let weak = weak.clone();
            move |key| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let key = key.to_string();
                {
                    let guard = state.borrow();
                    open_folder_picker(&guard, &key);
                }
                let mut guard = state.borrow_mut();
                refresh_log(&window, &mut guard);
            }
        });

        window.on_search_changed({
            let state = state.clone();
            let weak = weak.clone();
            move |text| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let text = text.to_string();
                let mut guard = state.borrow_mut();
                guard.search = text.clone();
                window.set_search_text(text.into());
                refresh_library(&window, &mut guard);
            }
        });

        window.on_global_field_changed({
            let state = state.clone();
            let weak = weak.clone();
            move |key, value| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let key = key.to_string();
                let Some(desc) = global_descs().into_iter().find(|desc| desc.key == key) else {
                    return;
                };
                let raw = match desc.kind {
                    KIND_TRI => match value.as_str() {
                        TRI_INHERIT => "-1".to_string(),
                        TRI_OFF => "0".to_string(),
                        _ => "1".to_string(),
                    },
                    _ => value.to_string(),
                };
                let is_choice = matches!(desc.kind, KIND_TRI | KIND_CHOICE);
                guard.global_draft.insert(key, raw);
                if is_choice {
                    refresh_global_fields(&window, &mut guard);
                }
            }
        });

        window.on_game_field_changed({
            let state = state.clone();
            let weak = weak.clone();
            move |key, value| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let key = key.to_string();
                let Some(desc) = game_descs().into_iter().find(|desc| desc.key == key) else {
                    return;
                };
                let raw = match desc.kind {
                    KIND_TRI => match value.as_str() {
                        TRI_INHERIT => "-1".to_string(),
                        TRI_OFF => "0".to_string(),
                        _ => "1".to_string(),
                    },
                    _ => value.to_string(),
                };
                let is_choice = matches!(desc.kind, KIND_TRI | KIND_CHOICE);
                guard.game_draft.insert(key, raw);
                if is_choice {
                    refresh_game_fields(&window, &mut guard);
                }
            }
        });

        window.on_runtime_selected({
            let state = state.clone();
            let weak = weak.clone();
            move |path| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let path = path.to_string();
                let kind = guard
                    .store
                    .runtimes()
                    .iter()
                    .find(|runtime| runtime.path.display().to_string() == path)
                    .map(|runtime| runtime.kind);
                let mut settings = guard.store.settings().clone();
                match kind {
                    Some(RuntimeKind::Proton) => {
                        settings.runtime.kind = "proton".into();
                        settings.runtime.proton_path = Some(path.clone());
                    }
                    Some(RuntimeKind::Wine) => {
                        settings.runtime.kind = "wine".into();
                        settings.runtime.wine_path = Some(path.clone());
                    }
                    _ => {}
                }
                guard.store.save_settings(settings);
                guard.store.log(format!("The runtime {path} was selected."));
                refresh_runtimes(&window, &mut guard);
                refresh_runtime_settings(&window, &mut guard);
                refresh_log(&window, &mut guard);
            }
        });

        window.on_setting_changed({
            let state = state.clone();
            let weak = weak.clone();
            move |key, value| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let mut settings: AppSettings = guard.store.settings().clone();
                let value = value.to_string();
                match key.as_str() {
                    "runtime.kind" => settings.runtime.kind = value,
                    "runtime.customCommand" => settings.runtime.custom_command = value,
                    "runtime.wineDllOverrides" => settings.runtime.wine_dll_overrides = value,
                    "runtime.compatDataPath" => {
                        settings.runtime.compat_data_path = if value.trim().is_empty() {
                            None
                        } else {
                            Some(value)
                        }
                    }
                    "sseFolder" => {
                        settings.sse_folder = if value.trim().is_empty() {
                            None
                        } else {
                            Some(value)
                        }
                    }
                    "configPath" => {
                        settings.config_path = if value.trim().is_empty() {
                            None
                        } else {
                            Some(value)
                        }
                    }
                    _ => return,
                }
                guard.store.save_settings(settings);
                refresh_runtime_settings(&window, &mut guard);
                refresh_payload(&window, &mut guard);
            }
        });
    }

    {
        let mut guard = state.borrow_mut();
        refresh_all(&window, &mut guard);
    }

    // The output of the runtime arrives in the background – a timer collects
    // it and shows it in the log of the interface.  The timer lives as long
    // as the interface runs.
    let timer = Timer::default();
    {
        let state = state.clone();
        let weak = window.as_weak();
        timer.start(TimerMode::Repeated, Duration::from_millis(300), move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let Ok(mut guard) = state.try_borrow_mut() else {
                return;
            };
            let before = guard.store.log_lines().len();
            guard.store.poll();
            if guard.store.log_lines().len() != before {
                refresh_log(&window, &mut guard);
            }
            // A folder that was chosen is written into the settings – the
            // fields of the interface are only updated then, so that the
            // text the user types is not overwritten.
            if collect_folder_results(&mut guard) {
                refresh_runtime_settings(&window, &mut guard);
                refresh_payload(&window, &mut guard);
                refresh_log(&window, &mut guard);
            }
        });
    }

    // `--self-test` builds the interface and exits again.  It is used by the
    // continuous integration to make sure that the whole interface can be
    // created – without a display the window is not shown.
    if std::env::args().any(|arg| arg == "--self-test") {
        println!(
            "The interface was created with {} games.",
            state.borrow().store.games().len()
        );
        return Ok(());
    }

    window.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::defaults::{default_global_config, game_list};
    use crate::core::persist::RuntimeSettings;

    #[test]
    fn the_default_configuration_is_complete() {
        let config = default_global_config();
        let draft = load_global_draft(&config);
        for desc in global_descs() {
            assert!(draft.contains_key(desc.key), "missing {}", desc.key);
        }
        assert!(game_list(&config).is_empty());
    }

    #[test]
    fn the_tri_state_values_are_translated() {
        assert_eq!(display_value(KIND_TRI, "-1"), "Inherit");
        assert_eq!(display_value(KIND_TRI, "0"), "Off");
        assert_eq!(display_value(KIND_TRI, "1"), "On");
    }

    #[test]
    fn lists_are_split_at_the_commas() {
        let value = config_value(KIND_LIST, "1.2.3.4, 5.6.7.8");
        assert_eq!(as_list(Some(&value)), vec!["1.2.3.4", "5.6.7.8"]);
    }

    #[test]
    fn the_dlc_list_is_parsed() {
        let value = config_value(KIND_DLC, "1=First; -2=Second");
        let dlcs = as_dlcs(Some(&value));
        assert_eq!(dlcs.len(), 2);
        assert_eq!(dlcs[0].dlc_id, "1");
        assert!(!dlcs[0].disabled);
        assert!(dlcs[1].disabled);
    }

    #[test]
    fn the_runtime_settings_survive_a_round_trip() {
        let settings = RuntimeSettings {
            kind: "proton".into(),
            wine_dll_overrides: "winemenubuilder.exe=d".into(),
            ..Default::default()
        };
        let text = crate::core::persist::serialise_settings(&AppSettings {
            runtime: settings.clone(),
            ..Default::default()
        });
        let parsed = crate::core::persist::parse_settings(&text);
        assert_eq!(parsed.runtime, settings);
    }
}
