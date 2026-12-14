//! Default values and the description of the settings that are shown in the UI.
//!
//! The globals mirror `CConfig.LoadDefault(true)` and the per game values the
//! `CApp` constructor of the SmartSteamEmu launcher, so a fresh profile
//! behaves exactly like a fresh Windows installation.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Value of a tri-state setting that inherits the global setting.
pub const INHERIT: i32 = -1;

/// Kind of a setting, used by the generic settings editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// A checkbox.
    Bool,
    /// A whole number.
    Int,
    /// A free text field.
    Text,
    /// A tri-state checkbox: inherit / off / on.
    Tri,
    /// A drop down with a fixed list of options.
    Choice,
    /// A list of strings that is edited as a comma separated text.
    List,
}

impl FieldKind {
    /// The numeric representation used in the UI layer.
    pub fn as_code(self) -> i32 {
        match self {
            FieldKind::Bool => 0,
            FieldKind::Int => 1,
            FieldKind::Text => 2,
            FieldKind::Tri => 3,
            FieldKind::Choice => 4,
            FieldKind::List => 5,
        }
    }
}

/// Description of a single setting.
#[derive(Clone, Copy, Debug)]
pub struct FieldDesc {
    /// The key inside the configuration dictionary.
    pub key: &'static str,
    /// The label that is shown to the user.
    pub label: &'static str,
    /// How the value is edited.
    pub kind: FieldKind,
    /// The available options of a [`FieldKind::Choice`] setting.
    pub options: &'static [&'static str],
    /// A short explanation that is shown as a tooltip.
    pub help: &'static str,
}

const fn field(
    key: &'static str,
    label: &'static str,
    kind: FieldKind,
    options: &'static [&'static str],
    help: &'static str,
) -> FieldDesc {
    FieldDesc {
        key,
        label,
        kind,
        options,
        help,
    }
}

/// The settings of a single game (the properties of `CApp`).
pub const GAME_FIELDS: &[FieldDesc] = &[
    field(
        "IconPath",
        "Icon",
        FieldKind::Text,
        &[],
        "Path of a custom icon",
    ),
    field(
        "GameName",
        "Game name",
        FieldKind::Text,
        &[],
        "The name of the game in the library",
    ),
    field(
        "Category",
        "Category",
        FieldKind::Text,
        &[],
        "Grouping of the game in the library",
    ),
    field(
        "Path",
        "Executable",
        FieldKind::Text,
        &[],
        "The Windows executable of the game",
    ),
    field(
        "CommandLine",
        "Command line",
        FieldKind::Text,
        &[],
        "Extra arguments for the game",
    ),
    field(
        "StartIn",
        "Working directory",
        FieldKind::Text,
        &[],
        "The directory the game is started in",
    ),
    field(
        "Persist",
        "Persist",
        FieldKind::Bool,
        &[],
        "Keep the save games between the runs",
    ),
    field(
        "InjectDll",
        "Inject DLL",
        FieldKind::Bool,
        &[],
        "Inject the emulator into the game process",
    ),
    field(
        "Use64Launcher",
        "Use the 64 bit loader",
        FieldKind::Bool,
        &[],
        "Start SmartSteamLoader_x64.exe",
    ),
    field(
        "AvatarPath",
        "Avatar",
        FieldKind::Text,
        &[],
        "Path of the avatar image",
    ),
    field(
        "PersonaName",
        "Persona name",
        FieldKind::Text,
        &[],
        "The name that is shown in the overlay",
    ),
    field(
        "AppId",
        "AppID",
        FieldKind::Int,
        &[],
        "The Steam application id",
    ),
    field(
        "SteamIdGeneration",
        "Steam ID generation",
        FieldKind::Choice,
        &["Static", "Random", "PersonaName", "ip", "GenerateRandom"],
        "How the Steam id is created",
    ),
    field(
        "ManualSteamId",
        "Manual Steam ID",
        FieldKind::Int,
        &[],
        "Used when the id is generated manually",
    ),
    field(
        "Language",
        "Language",
        FieldKind::Text,
        &[],
        "The language of the Steam client",
    ),
    field(
        "LowViolence",
        "Low violence",
        FieldKind::Tri,
        &[],
        "Disables the violent content of the overlay",
    ),
    field(
        "StorageOnAppdata",
        "Store on appdata",
        FieldKind::Tri,
        &[],
        "Keeps the save games in the appdata directory",
    ),
    field(
        "SeparateStorageByName",
        "Separate storage by name",
        FieldKind::Tri,
        &[],
        "Uses a separate directory per game",
    ),
    field(
        "RemoteStoragePath",
        "Remote storage",
        FieldKind::Text,
        &[],
        "Directory of the remote storage",
    ),
    field(
        "AutomaticallyJoinInvite",
        "Automatically join invites",
        FieldKind::Tri,
        &[],
        "Joins invitations without a prompt",
    ),
    field(
        "EnableHTTP",
        "Enable HTTP",
        FieldKind::Tri,
        &[],
        "Enables the HTTP requests of the emulator",
    ),
    field(
        "EnableInGameVoice",
        "In game voice",
        FieldKind::Tri,
        &[],
        "Enables the voice chat",
    ),
    field(
        "EnableLobbyFilter",
        "Lobby filter",
        FieldKind::Tri,
        &[],
        "Filters the lobbies by the game version",
    ),
    field(
        "DisableFriendList",
        "Disable friend list",
        FieldKind::Tri,
        &[],
        "Hides the friend list",
    ),
    field(
        "DisableLeaderboard",
        "Disable leaderboard",
        FieldKind::Tri,
        &[],
        "Hides the leaderboard",
    ),
    field(
        "SecuredServer",
        "Secured server",
        FieldKind::Tri,
        &[],
        "Signs the requests to the master server",
    ),
    field("VR", "VR", FieldKind::Tri, &[], "Enables the VR support"),
    field(
        "QuickJoinHotkey",
        "Quick join hotkey",
        FieldKind::Text,
        &[],
        "Hotkey that joins the current lobby",
    ),
    field(
        "DisableGC",
        "Disable game statistics",
        FieldKind::Bool,
        &[],
        "Disables the Steam statistics",
    ),
    field(
        "Offline",
        "Offline",
        FieldKind::Tri,
        &[],
        "Starts the game in offline mode",
    ),
    field(
        "Extras",
        "Extras",
        FieldKind::Text,
        &[],
        "Additional lines for the launcher.ini",
    ),
    field(
        "FailOnNonExistenceStats",
        "Fail on missing statistics",
        FieldKind::Bool,
        &[],
        "Fails the achievements without statistics",
    ),
    field(
        "ListenPort",
        "Listen port",
        FieldKind::Int,
        &[],
        "The port of the server (-1 uses the global value)",
    ),
    field(
        "MaximumPort",
        "Maximum port",
        FieldKind::Int,
        &[],
        "The last port of the range (-1 uses the global value)",
    ),
    field(
        "DiscoveryInterval",
        "Discovery interval",
        FieldKind::Int,
        &[],
        "Seconds between two discoveries (-1 uses the global value)",
    ),
    field(
        "MaximumConnection",
        "Maximum connections",
        FieldKind::Int,
        &[],
        "The number of players (-1 uses the global value)",
    ),
    field(
        "DefaultDlcSubscribed",
        "Subscribe to the DLC by default",
        FieldKind::Bool,
        &[],
        "Activates every DLC unless it is disabled",
    ),
    field(
        "EnableDebugLogging",
        "Debug log",
        FieldKind::Tri,
        &[],
        "Writes a detailed log",
    ),
    field(
        "EnableOverlay",
        "Overlay",
        FieldKind::Tri,
        &[],
        "Shows the overlay",
    ),
    field(
        "EnableOnlinePlay",
        "Online play",
        FieldKind::Tri,
        &[],
        "Enables the online features",
    ),
    field(
        "EnableHookRefCount",
        "Hook reference count",
        FieldKind::Bool,
        &[],
        "Counts the hooks of the overlay",
    ),
    field(
        "OnlineKey",
        "Online key",
        FieldKind::Text,
        &[],
        "The key of the online service",
    ),
];

/// The global settings (the properties of `CConfig`).
pub const GLOBAL_FIELDS: &[FieldDesc] = &[
    field(
        "MasterServerAddress",
        "Master server",
        FieldKind::List,
        &[],
        "The addresses of the master servers, separated by a comma",
    ),
    field(
        "BroadcastAddress",
        "Broadcast address",
        FieldKind::List,
        &[],
        "The addresses the broadcasts are sent to, separated by a comma",
    ),
    field(
        "BanList",
        "Ban list",
        FieldKind::List,
        &[],
        "The identifiers of the banned players, separated by a comma",
    ),
    field(
        "SortBy",
        "Sort by",
        FieldKind::Choice,
        &["SortByName", "SortByDateAdded"],
        "The sort order of the library",
    ),
    field(
        "GroupBy",
        "Group by",
        FieldKind::Choice,
        &["GroupByNone", "GroupByType", "GroupByCategory"],
        "How the games are grouped",
    ),
    field(
        "WindowSizeX",
        "Window width",
        FieldKind::Int,
        &[],
        "The remembered width of the window",
    ),
    field(
        "WindowSizeY",
        "Window height",
        FieldKind::Int,
        &[],
        "The remembered height of the window",
    ),
    field(
        "WindowPosX",
        "Window position X",
        FieldKind::Int,
        &[],
        "The remembered horizontal position",
    ),
    field(
        "WindowPosY",
        "Window position Y",
        FieldKind::Int,
        &[],
        "The remembered vertical position",
    ),
    field(
        "HideMissingShortcut",
        "Hide missing shortcuts",
        FieldKind::Bool,
        &[],
        "Hides the games whose shortcut is missing",
    ),
    field(
        "HideToTray",
        "Hide to tray",
        FieldKind::Bool,
        &[],
        "Minimizes the launcher into the tray",
    ),
    field(
        "ParanoidMode",
        "Paranoid mode",
        FieldKind::Bool,
        &[],
        "Hides the information that could identify the player",
    ),
    field(
        "AvatarPath",
        "Avatar",
        FieldKind::Text,
        &[],
        "Path of the avatar image",
    ),
    field(
        "PersonaName",
        "Persona name",
        FieldKind::Text,
        &[],
        "The default name of the player",
    ),
    field(
        "SteamIdGeneration",
        "Steam ID generation",
        FieldKind::Choice,
        &["Static", "Random", "PersonaName", "ip", "GenerateRandom"],
        "How the Steam id is created",
    ),
    field(
        "ManualSteamId",
        "Manual Steam ID",
        FieldKind::Int,
        &[],
        "Used when the id is generated manually",
    ),
    field(
        "Language",
        "Language",
        FieldKind::Text,
        &[],
        "The language of the Steam client",
    ),
    field(
        "LowViolence",
        "Low violence",
        FieldKind::Bool,
        &[],
        "Disables the violent content of the overlay",
    ),
    field(
        "StorageOnAppdata",
        "Store on appdata",
        FieldKind::Bool,
        &[],
        "Keeps the save games in the appdata directory",
    ),
    field(
        "SeparateStorageByName",
        "Separate storage by name",
        FieldKind::Bool,
        &[],
        "Uses a separate directory per game",
    ),
    field(
        "AutomaticallyJoinInvite",
        "Automatically join invites",
        FieldKind::Bool,
        &[],
        "Joins invitations without a prompt",
    ),
    field(
        "EnableHTTP",
        "Enable HTTP",
        FieldKind::Bool,
        &[],
        "Enables the HTTP requests of the emulator",
    ),
    field(
        "EnableInGameVoice",
        "In game voice",
        FieldKind::Bool,
        &[],
        "Enables the voice chat",
    ),
    field(
        "EnableLobbyFilter",
        "Lobby filter",
        FieldKind::Bool,
        &[],
        "Filters the lobbies by the game version",
    ),
    field(
        "DisableFriendList",
        "Disable friend list",
        FieldKind::Bool,
        &[],
        "Hides the friend list",
    ),
    field(
        "DisableLeaderboard",
        "Disable leaderboard",
        FieldKind::Bool,
        &[],
        "Hides the leaderboard",
    ),
    field(
        "SecuredServer",
        "Secured server",
        FieldKind::Bool,
        &[],
        "Signs the requests to the master server",
    ),
    field(
        "EnableVR",
        "VR",
        FieldKind::Bool,
        &[],
        "Enables the VR support",
    ),
    field(
        "Offline",
        "Offline",
        FieldKind::Bool,
        &[],
        "Starts the game in offline mode",
    ),
    field(
        "QuickJoinHotkey",
        "Quick join hotkey",
        FieldKind::Text,
        &[],
        "Hotkey that joins the current lobby",
    ),
    field(
        "EnableLog",
        "Debug log",
        FieldKind::Bool,
        &[],
        "Writes a detailed log",
    ),
    field(
        "CleanLog",
        "Clean the log",
        FieldKind::Bool,
        &[],
        "Empties the log before a run",
    ),
    field(
        "MarkLogHotkey",
        "Mark log hotkey",
        FieldKind::Text,
        &[],
        "Hotkey that marks a log entry",
    ),
    field(
        "LogFilter",
        "Log filter",
        FieldKind::Text,
        &[],
        "Only the matching entries are written",
    ),
    field(
        "Minidump",
        "Minidump",
        FieldKind::Bool,
        &[],
        "Writes a minidump when the game crashes",
    ),
    field(
        "ListenPort",
        "Listen port",
        FieldKind::Int,
        &[],
        "The port of the server",
    ),
    field(
        "MaximumPort",
        "Maximum port",
        FieldKind::Int,
        &[],
        "The last port of the range",
    ),
    field(
        "DiscoveryInterval",
        "Discovery interval",
        FieldKind::Int,
        &[],
        "Seconds between two discoveries",
    ),
    field(
        "MaximumConnection",
        "Maximum connections",
        FieldKind::Int,
        &[],
        "The number of players",
    ),
    field(
        "AllowAnyoneConnect",
        "Allow anyone to connect",
        FieldKind::Bool,
        &[],
        "Does not ask for a password",
    ),
    field(
        "AdminPass",
        "Admin password",
        FieldKind::Text,
        &[],
        "Password of the administration",
    ),
    field(
        "EnableOverlay",
        "Overlay",
        FieldKind::Bool,
        &[],
        "Shows the overlay",
    ),
    field(
        "EnableOnlinePlay",
        "Online play",
        FieldKind::Bool,
        &[],
        "Enables the online features",
    ),
    field(
        "OverlayLanguage",
        "Overlay language",
        FieldKind::Text,
        &[],
        "Language of the overlay",
    ),
    field(
        "OverlayScreenshotHotkey",
        "Screenshot hotkey",
        FieldKind::Text,
        &[],
        "Hotkey of the overlay screenshot",
    ),
    field(
        "OnlineKey",
        "Online key",
        FieldKind::Text,
        &[],
        "The key of the online service",
    ),
];

/// A game of the library.
pub type GameEntry = BTreeMap<String, ConfigValue>;

/// The global configuration.
pub type GlobalConfig = BTreeMap<String, ConfigValue>;

/// A value of the configuration.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ConfigValue {
    /// A text value.
    Text(String),
    /// A whole number.
    Number(i64),
    /// A checkbox.
    Flag(bool),
    /// A list of strings.
    List(Vec<String>),
    /// A list of DLC entries.
    Dlcs(Vec<DlcEntry>),
    /// A list of games.
    Games(Vec<GameEntry>),
}

/// A DLC of a game.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct DlcEntry {
    /// The id of the DLC.
    #[serde(rename = "DlcId")]
    pub dlc_id: String,
    /// The name of the DLC.
    #[serde(rename = "DlcName")]
    pub dlc_name: String,
    /// Whether the DLC is disabled.
    #[serde(rename = "Disabled")]
    pub disabled: bool,
}

/// Returns the default global configuration.
pub fn default_global_config() -> GlobalConfig {
    let mut config: GlobalConfig = BTreeMap::new();
    config.insert("m_Apps".into(), ConfigValue::Games(Vec::new()));
    config.insert(
        "MasterServerAddress".into(),
        ConfigValue::List(vec!["188.40.40.201:27010".into()]),
    );
    config.insert(
        "BroadcastAddress".into(),
        ConfigValue::List(vec!["255.255.255.255".into()]),
    );
    config.insert("BanList".into(), ConfigValue::List(Vec::new()));
    config.insert("SortBy".into(), ConfigValue::Text("SortByName".into()));
    config.insert("GroupBy".into(), ConfigValue::Text("GroupByNone".into()));
    config.insert("WindowSizeX".into(), ConfigValue::Number(0));
    config.insert("WindowSizeY".into(), ConfigValue::Number(0));
    config.insert("WindowPosX".into(), ConfigValue::Number(-1));
    config.insert("WindowPosY".into(), ConfigValue::Number(-1));
    config.insert("HideMissingShortcut".into(), ConfigValue::Flag(false));
    config.insert("HideToTray".into(), ConfigValue::Flag(false));
    config.insert("ParanoidMode".into(), ConfigValue::Flag(false));
    config.insert("AvatarPath".into(), ConfigValue::Text("avatar.png".into()));
    config.insert(
        "PersonaName".into(),
        ConfigValue::Text("AccountName".into()),
    );
    config.insert(
        "SteamIdGeneration".into(),
        ConfigValue::Text("GenerateRandom".into()),
    );
    config.insert("ManualSteamId".into(), ConfigValue::Number(0));
    config.insert("Language".into(), ConfigValue::Text("English".into()));
    config.insert("LowViolence".into(), ConfigValue::Flag(false));
    config.insert("StorageOnAppdata".into(), ConfigValue::Flag(true));
    config.insert("SeparateStorageByName".into(), ConfigValue::Flag(false));
    config.insert("AutomaticallyJoinInvite".into(), ConfigValue::Flag(true));
    config.insert("EnableHTTP".into(), ConfigValue::Flag(false));
    config.insert("EnableInGameVoice".into(), ConfigValue::Flag(false));
    config.insert("EnableLobbyFilter".into(), ConfigValue::Flag(true));
    config.insert("DisableFriendList".into(), ConfigValue::Flag(false));
    config.insert("DisableLeaderboard".into(), ConfigValue::Flag(false));
    config.insert("SecuredServer".into(), ConfigValue::Flag(true));
    config.insert("EnableVR".into(), ConfigValue::Flag(false));
    config.insert("Offline".into(), ConfigValue::Flag(false));
    config.insert(
        "QuickJoinHotkey".into(),
        ConfigValue::Text("SHIFT + TAB".into()),
    );
    config.insert("EnableLog".into(), ConfigValue::Flag(false));
    config.insert("CleanLog".into(), ConfigValue::Flag(true));
    config.insert(
        "MarkLogHotkey".into(),
        ConfigValue::Text("CTRL + ALT + M".into()),
    );
    config.insert(
        "LogFilter".into(),
        ConfigValue::Text("User Logged On".into()),
    );
    config.insert("Minidump".into(), ConfigValue::Flag(true));
    config.insert("ListenPort".into(), ConfigValue::Number(31313));
    config.insert("MaximumPort".into(), ConfigValue::Number(10));
    config.insert("DiscoveryInterval".into(), ConfigValue::Number(3));
    config.insert("MaximumConnection".into(), ConfigValue::Number(200));
    config.insert("AllowAnyoneConnect".into(), ConfigValue::Flag(true));
    config.insert("AdminPass".into(), ConfigValue::Text(String::new()));
    config.insert("EnableOverlay".into(), ConfigValue::Flag(true));
    config.insert("EnableOnlinePlay".into(), ConfigValue::Flag(true));
    config.insert("OverlayLanguage".into(), ConfigValue::Text(String::new()));
    config.insert(
        "OverlayScreenshotHotkey".into(),
        ConfigValue::Text("F12".into()),
    );
    config.insert("OnlineKey".into(), ConfigValue::Text(String::new()));
    config
}

/// Returns the default entry of a game (mirrors `CApp`).
pub fn default_game_entry() -> GameEntry {
    let mut game: GameEntry = BTreeMap::new();
    game.insert("BroadcastAddress".into(), ConfigValue::List(Vec::new()));
    game.insert("DlcList".into(), ConfigValue::Dlcs(Vec::new()));
    game.insert("DirectPatchList".into(), ConfigValue::List(Vec::new()));
    game.insert("IconPath".into(), ConfigValue::Text(String::new()));
    game.insert("GameName".into(), ConfigValue::Text(String::new()));
    game.insert("Category".into(), ConfigValue::Text(String::new()));
    game.insert("Path".into(), ConfigValue::Text(String::new()));
    game.insert("CommandLine".into(), ConfigValue::Text(String::new()));
    game.insert("StartIn".into(), ConfigValue::Text(String::new()));
    game.insert("Persist".into(), ConfigValue::Flag(false));
    game.insert("InjectDll".into(), ConfigValue::Flag(false));
    game.insert("Use64Launcher".into(), ConfigValue::Flag(false));
    game.insert("AvatarPath".into(), ConfigValue::Text(String::new()));
    game.insert("PersonaName".into(), ConfigValue::Text(String::new()));
    game.insert("AppId".into(), ConfigValue::Number(0));
    game.insert("SteamIdGeneration".into(), ConfigValue::Text(String::new()));
    game.insert("ManualSteamId".into(), ConfigValue::Number(-1));
    game.insert("Language".into(), ConfigValue::Text(String::new()));
    game.insert("LowViolence".into(), ConfigValue::Number(INHERIT as i64));
    game.insert(
        "StorageOnAppdata".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert(
        "SeparateStorageByName".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert("RemoteStoragePath".into(), ConfigValue::Text(String::new()));
    game.insert(
        "AutomaticallyJoinInvite".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert("EnableHTTP".into(), ConfigValue::Number(INHERIT as i64));
    game.insert(
        "EnableInGameVoice".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert(
        "EnableLobbyFilter".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert(
        "DisableFriendList".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert(
        "DisableLeaderboard".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert("SecuredServer".into(), ConfigValue::Number(INHERIT as i64));
    game.insert("VR".into(), ConfigValue::Number(INHERIT as i64));
    game.insert("QuickJoinHotkey".into(), ConfigValue::Text(String::new()));
    game.insert("DisableGC".into(), ConfigValue::Flag(false));
    game.insert("Offline".into(), ConfigValue::Number(INHERIT as i64));
    game.insert("Extras".into(), ConfigValue::Text(String::new()));
    game.insert("FailOnNonExistenceStats".into(), ConfigValue::Flag(false));
    game.insert("ListenPort".into(), ConfigValue::Number(-1));
    game.insert("MaximumPort".into(), ConfigValue::Number(-1));
    game.insert("DiscoveryInterval".into(), ConfigValue::Number(-1));
    game.insert("MaximumConnection".into(), ConfigValue::Number(-1));
    game.insert("DefaultDlcSubscribed".into(), ConfigValue::Flag(true));
    game.insert(
        "EnableDebugLogging".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert("EnableOverlay".into(), ConfigValue::Number(INHERIT as i64));
    game.insert(
        "EnableOnlinePlay".into(),
        ConfigValue::Number(INHERIT as i64),
    );
    game.insert("EnableHookRefCount".into(), ConfigValue::Flag(true));
    game.insert("OnlineKey".into(), ConfigValue::Text(String::new()));
    game
}

/// Reads a text value.
pub fn as_text(value: Option<&ConfigValue>) -> String {
    match value {
        Some(ConfigValue::Text(text)) => text.clone(),
        Some(ConfigValue::Number(number)) => number.to_string(),
        Some(ConfigValue::Flag(flag)) => flag.to_string(),
        _ => String::new(),
    }
}

/// Reads a number.
pub fn as_number(value: Option<&ConfigValue>) -> i64 {
    match value {
        Some(ConfigValue::Number(number)) => *number,
        Some(ConfigValue::Text(text)) => text.parse().unwrap_or(0),
        Some(ConfigValue::Flag(flag)) => i64::from(*flag),
        _ => 0,
    }
}

/// Reads a checkbox.
pub fn as_flag(value: Option<&ConfigValue>) -> bool {
    match value {
        Some(ConfigValue::Flag(flag)) => *flag,
        Some(ConfigValue::Number(number)) => *number != 0,
        Some(ConfigValue::Text(text)) => text.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// Reads a list of strings.
pub fn as_list(value: Option<&ConfigValue>) -> Vec<String> {
    match value {
        Some(ConfigValue::List(items)) => items.clone(),
        Some(ConfigValue::Text(text)) if !text.is_empty() => vec![text.clone()],
        _ => Vec::new(),
    }
}

/// Reads the DLC list.
pub fn as_dlcs(value: Option<&ConfigValue>) -> Vec<DlcEntry> {
    match value {
        Some(ConfigValue::Dlcs(entries)) => entries.clone(),
        _ => Vec::new(),
    }
}

/// Fills in the values that are missing in an older configuration file.
pub fn normalise_global_config(config: GlobalConfig) -> GlobalConfig {
    let mut merged = default_global_config();
    for (key, value) in config {
        merged.insert(key, value);
    }
    merged
}

/// Fills in the values that are missing in an older configuration file.
pub fn normalise_game_entry(game: GameEntry) -> GameEntry {
    let mut merged = default_game_entry();
    for (key, value) in game {
        merged.insert(key, value);
    }
    merged
}

/// The games of a configuration.
pub fn game_list(config: &GlobalConfig) -> Vec<GameEntry> {
    match config.get("m_Apps") {
        Some(ConfigValue::Games(games)) => games.clone(),
        _ => Vec::new(),
    }
}

/// Replaces the games of a configuration.
pub fn set_game_list(config: &mut GlobalConfig, games: Vec<GameEntry>) {
    config.insert("m_Apps".into(), ConfigValue::Games(games));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_contain_every_documented_field() {
        let config = default_global_config();
        for desc in GLOBAL_FIELDS {
            assert!(
                config.contains_key(desc.key),
                "the global configuration is missing {}",
                desc.key
            );
        }

        let game = default_game_entry();
        for desc in GAME_FIELDS {
            assert!(
                game.contains_key(desc.key),
                "the game configuration is missing {}",
                desc.key
            );
        }
    }

    #[test]
    fn tri_state_defaults_inherit() {
        let game = default_game_entry();
        assert_eq!(as_number(game.get("LowViolence")), INHERIT as i64);
        assert_eq!(as_number(game.get("EnableOverlay")), INHERIT as i64);
        assert_eq!(as_number(game.get("ManualSteamId")), -1);
    }
}
