//! `launcher.ini` writer.
//!
//! This is a faithful port of `Launcher.WriteIniAndLaunch` from the
//! SmartSteamEmu launcher (the C# sources of `HellCatz2000/SmartSteamEmu`).
//! The file is read by `SmartSteamLoader.exe` through the Windows profile API,
//! therefore it is encoded as UTF-16LE with a byte order mark and CRLF line
//! endings – exactly what `new StreamWriter(fs, Encoding.Unicode)` produces on
//! Windows.

use crate::core::defaults::{
    as_flag, as_list, as_number, as_text, ConfigValue, GameEntry, GlobalConfig, INHERIT,
};

/// The tri-state of a setting that inherits the global value.
fn tri(value: i64, fallback: bool) -> bool {
    if value == INHERIT as i64 {
        fallback
    } else {
        value == 1
    }
}

/// C# `bool.ToString()` → `"True"` / `"False"`.
fn bool_text(value: bool) -> &'static str {
    if value {
        "True"
    } else {
        "False"
    }
}

/// Resolves a possibly relative path against the SmartSteamEmu folder.
///
/// This is the port of `CApp.GetAbsolutePath`: a path that contains a colon
/// is a Windows path and is used as it is, a path that starts with a
/// backslash loses that backslash and every other path is combined with the
/// folder of the emulator.
fn absolute_path(value: &str, base_dir: &str) -> String {
    if value.is_empty() {
        return base_dir.to_string();
    }
    if value.contains(':') {
        return value.to_string(); // already a Windows path
    }
    if value.starts_with('/') {
        return value.to_string(); // already an absolute path
    }
    let relative = value.strip_prefix('\\').unwrap_or(value);
    if relative.is_empty() {
        return base_dir.to_string();
    }
    format!("{}/{}", base_dir.trim_end_matches('/'), relative)
}

/// Builds the content of `launcher.ini`.
pub fn build_launcher_ini(
    game: &GameEntry,
    config: &GlobalConfig,
    sse_folder: &str,
    to_windows_path: &dyn Fn(&str) -> String,
    extra_args: &str,
) -> String {
    let get_game = |key: &str| game.get(key);
    let get_config = |key: &str| config.get(key);

    let low_violence = tri(
        as_number(get_game("LowViolence")),
        as_flag(get_config("LowViolence")),
    );
    let storage_on_appdata = tri(
        as_number(get_game("StorageOnAppdata")),
        as_flag(get_config("StorageOnAppdata")),
    );
    let separate_storage = tri(
        as_number(get_game("SeparateStorageByName")),
        as_flag(get_config("SeparateStorageByName")),
    );
    let automatically_join = tri(
        as_number(get_game("AutomaticallyJoinInvite")),
        as_flag(get_config("AutomaticallyJoinInvite")),
    );
    let enable_http = tri(
        as_number(get_game("EnableHTTP")),
        as_flag(get_config("EnableHTTP")),
    );
    let enable_voice = tri(
        as_number(get_game("EnableInGameVoice")),
        as_flag(get_config("EnableInGameVoice")),
    );
    let enable_lobby = tri(
        as_number(get_game("EnableLobbyFilter")),
        as_flag(get_config("EnableLobbyFilter")),
    );
    let disable_friend_list = tri(
        as_number(get_game("DisableFriendList")),
        as_flag(get_config("DisableFriendList")),
    );
    let disable_leaderboard = tri(
        as_number(get_game("DisableLeaderboard")),
        as_flag(get_config("DisableLeaderboard")),
    );
    let secured_server = tri(
        as_number(get_game("SecuredServer")),
        as_flag(get_config("SecuredServer")),
    );
    let enable_vr = tri(as_number(get_game("VR")), as_flag(get_config("EnableVR")));
    let offline = tri(
        as_number(get_game("Offline")),
        as_flag(get_config("Offline")),
    );
    let enable_overlay = tri(
        as_number(get_game("EnableOverlay")),
        as_flag(get_config("EnableOverlay")),
    );
    let enable_online = tri(
        as_number(get_game("EnableOnlinePlay")),
        as_flag(get_config("EnableOnlinePlay")),
    );
    let enable_log = tri(
        as_number(get_game("EnableDebugLogging")),
        as_flag(get_config("EnableLog")),
    );

    let manual_steam_id = {
        let manual = as_number(get_game("ManualSteamId"));
        if manual == -1 {
            as_number(get_config("ManualSteamId"))
        } else {
            manual
        }
    };

    let game_avatar = as_text(get_game("AvatarPath"));
    let config_avatar = as_text(get_config("AvatarPath"));
    let avatar_path = if game_avatar.is_empty() {
        if config_avatar == "avatar.png" {
            config_avatar
        } else {
            to_windows_path(&absolute_path(&config_avatar, sse_folder))
        }
    } else {
        to_windows_path(&absolute_path(&game_avatar, sse_folder))
    };

    let mut persona_name = as_text(get_game("PersonaName"));
    if persona_name.is_empty() {
        persona_name = as_text(get_config("PersonaName"));
    }
    let mut steam_id_generation = as_text(get_game("SteamIdGeneration"));
    if steam_id_generation.is_empty() {
        steam_id_generation = as_text(get_config("SteamIdGeneration"));
    }
    let mut quick_join_hotkey = as_text(get_game("QuickJoinHotkey"));
    if quick_join_hotkey.is_empty() {
        quick_join_hotkey = as_text(get_config("QuickJoinHotkey"));
    }
    let mut language = as_text(get_game("Language"));
    if language.is_empty() {
        language = as_text(get_config("Language"));
    }
    let mut overlay_language = as_text(get_config("OverlayLanguage"));

    // The upstream launcher only rewrites the language of the emulator when an
    // overlay language is configured and it maps the Chinese names to the
    // identifiers that the Steam client expects.
    if !overlay_language.trim().is_empty() {
        let lowered = language.to_lowercase();
        if lowered == "simplified chinese" {
            language = "schinese".to_string();
        } else if lowered == "traditional chinese" {
            language = "tchinese".to_string();
        }

        let lowered = overlay_language.to_lowercase();
        if lowered == "simplified chinese" {
            overlay_language = "schinese".to_string();
        } else if lowered == "traditional chinese" {
            overlay_language = "tchinese".to_string();
        }
    }

    let master_server: String = as_list(get_config("MasterServerAddress"))
        .iter()
        .map(|entry| format!("{entry} "))
        .collect();

    let use_global_broadcast = as_number(get_game("ListenPort")) == -1;
    let broadcast_source = if use_global_broadcast {
        as_list(get_config("BroadcastAddress"))
    } else {
        as_list(get_game("BroadcastAddress"))
    };
    let broadcast_address: String = broadcast_source
        .iter()
        .map(|entry| format!("{entry} "))
        .collect();

    let listen_port = if use_global_broadcast {
        as_number(get_config("ListenPort"))
    } else {
        as_number(get_game("ListenPort"))
    };
    let maximum_port = {
        let value = as_number(get_game("MaximumPort"));
        if value == -1 {
            as_number(get_config("MaximumPort"))
        } else {
            value
        }
    };
    let discovery_interval = {
        let value = as_number(get_game("DiscoveryInterval"));
        if value == -1 {
            as_number(get_config("DiscoveryInterval"))
        } else {
            value
        }
    };
    let maximum_connection = {
        let value = as_number(get_game("MaximumConnection"));
        if value == -1 {
            as_number(get_config("MaximumConnection"))
        } else {
            value
        }
    };

    // The upstream launcher appends the extra command line without a separator.
    let mut command_line = as_text(get_game("CommandLine"));
    if !extra_args.is_empty() {
        command_line = format!("{command_line}{extra_args}");
    }

    let mut lines: Vec<String> = Vec::new();

    lines.push("# This file is generated by and will be overwritten by SSELauncher".into());
    lines.push("#".into());
    lines.push(String::new());
    lines.push(String::new());

    lines.push("[Launcher]".into());
    lines.push(format!(
        "Target = {}",
        to_windows_path(&absolute_path(&as_text(get_game("Path")), sse_folder))
    ));
    lines.push(format!(
        "StartIn = {}",
        to_windows_path(&absolute_path(&as_text(get_game("StartIn")), sse_folder))
    ));
    lines.push(format!("CommandLine = {command_line}"));
    lines.push(format!(
        "SteamClientPath = {}",
        to_windows_path(&format!("{sse_folder}/SmartSteamEmu.dll"))
    ));
    lines.push(format!(
        "SteamClientPath64 = {}",
        to_windows_path(&format!("{sse_folder}/SmartSteamEmu64.dll"))
    ));
    lines.push(format!(
        "Persist = {}",
        i32::from(as_flag(get_game("Persist")))
    ));
    lines.push(format!(
        "ParanoidMode = {}",
        i32::from(as_flag(get_config("ParanoidMode")))
    ));
    lines.push(format!(
        "InjectDll = {}",
        i32::from(as_flag(get_game("InjectDll")))
    ));
    lines.push(String::new());

    lines.push("[SmartSteamEmu]".into());
    lines.push(format!("AvatarFilename = {avatar_path}"));
    lines.push(format!("PersonaName = {persona_name}"));
    lines.push(format!("AppId = {}", as_number(get_game("AppId"))));
    lines.push(format!("SteamIdGeneration = {steam_id_generation}"));
    lines.push(format!("ManualSteamId = {manual_steam_id}"));
    lines.push(format!("Language = {language}"));
    lines.push(format!("LowViolence = {}", bool_text(low_violence)));
    lines.push(format!(
        "StorageOnAppdata = {}",
        bool_text(storage_on_appdata)
    ));
    lines.push(format!(
        "SeparateStorageByName = {}",
        bool_text(separate_storage)
    ));
    let remote_storage = as_text(get_game("RemoteStoragePath"));
    if !remote_storage.trim().is_empty() {
        lines.push(format!(
            "RemoteStoragePath = {}",
            to_windows_path(&absolute_path(&remote_storage, sse_folder))
        ));
    }
    lines.push(format!(
        "AutomaticallyJoinInvite = {}",
        bool_text(automatically_join)
    ));
    lines.push(format!("EnableHTTP = {}", bool_text(enable_http)));
    lines.push(format!("EnableInGameVoice = {}", bool_text(enable_voice)));
    lines.push(format!("EnableLobbyFilter = {}", bool_text(enable_lobby)));
    lines.push(format!(
        "DisableFriendList = {}",
        bool_text(disable_friend_list)
    ));
    lines.push(format!(
        "DisableLeaderboard = {}",
        bool_text(disable_leaderboard)
    ));
    lines.push(format!(
        "DisableGC = {}",
        bool_text(as_flag(get_game("DisableGC")))
    ));
    lines.push(format!("SecuredServer = {}", bool_text(secured_server)));
    lines.push(format!("VR = {}", bool_text(enable_vr)));
    lines.push(format!("Offline = {}", bool_text(offline)));
    lines.push(format!("QuickJoinHotkey = {quick_join_hotkey}"));
    lines.push(format!("MasterServer = {master_server}"));
    lines.push(format!("MasterServerGoldSrc = {master_server}"));
    lines.push(as_text(get_game("Extras")));
    lines.push(String::new());

    lines.push("[Achievements]".into());
    lines.push(format!(
        "FailOnNonExistenceStats = {}",
        bool_text(as_flag(get_game("FailOnNonExistenceStats")))
    ));
    lines.push(String::new());

    lines.push("[SSEOverlay]".into());
    lines.push(format!("DisableOverlay = {}", bool_text(!enable_overlay)));
    lines.push(format!("OnlineMode = {}", bool_text(enable_online)));
    lines.push(format!("Language = {overlay_language}"));
    lines.push(format!(
        "ScreenshotHotkey = {}",
        as_text(get_config("OverlayScreenshotHotkey"))
    ));
    lines.push(format!(
        "HookRefCount = {}",
        bool_text(as_flag(get_game("EnableHookRefCount")))
    ));
    let game_online_key = as_text(get_game("OnlineKey"));
    let online_key = if game_online_key.trim().is_empty() {
        as_text(get_config("OnlineKey"))
    } else {
        game_online_key
    };
    lines.push(format!("OnlineKey = {online_key}"));
    lines.push(String::new());

    lines.push("[DirectPatch]".into());
    for patch in as_list(get_game("DirectPatchList")) {
        lines.push(patch);
    }
    lines.push(String::new());

    lines.push("[Debug]".into());
    lines.push(format!("EnableLog = {}", bool_text(enable_log)));
    lines.push(format!(
        "MarkLogHotkey = {}",
        as_text(get_config("MarkLogHotkey"))
    ));
    lines.push(format!("LogFilter = {}", as_text(get_config("LogFilter"))));
    lines.push(format!(
        "Minidump = {}",
        bool_text(as_flag(get_config("Minidump")))
    ));
    lines.push(String::new());

    lines.push("[DLC]".into());
    lines.push(format!(
        "Default = {}",
        bool_text(as_flag(get_game("DefaultDlcSubscribed")))
    ));
    if let Some(ConfigValue::Dlcs(dlcs)) = get_game("DlcList") {
        for dlc in dlcs {
            if !dlc.disabled {
                lines.push(format!("{} = {}", dlc.dlc_id, dlc.dlc_name));
            }
        }
    }
    lines.push(String::new());

    lines.push("[Networking]".into());
    lines.push(format!("BroadcastAddress = {broadcast_address}"));
    lines.push(format!("ListenPort = {listen_port}"));
    lines.push(format!("MaximumPort = {maximum_port}"));
    lines.push(format!("DiscoveryInterval = {discovery_interval}"));
    lines.push(format!("MaximumConnection = {maximum_connection}"));
    lines.push(String::new());

    lines.push("[PlayerManagement]".into());
    lines.push(format!(
        "AllowAnyoneConnect = {}",
        bool_text(as_flag(get_config("AllowAnyoneConnect")))
    ));
    lines.push(format!(
        "AdminPassword = {}",
        as_text(get_config("AdminPass"))
    ));
    for ban in as_list(get_config("BanList")) {
        lines.push(format!("{ban} = 0"));
    }
    lines.push(String::new());

    // `StreamWriter.WriteLine` on Windows terminates every line with CRLF.
    let mut out = String::new();
    for line in lines {
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out
}

/// Encodes text as UTF-16LE including the byte order mark.
pub fn encode_utf16(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 2 + 2);
    out.push(0xff);
    out.push(0xfe);
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::defaults::{default_game_entry, default_global_config};

    fn windows(path: &str) -> String {
        crate::core::winpath::linux_to_windows_path(path)
    }

    #[test]
    fn writes_every_section() {
        let mut game = default_game_entry();
        game.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        game.insert("AppId".into(), ConfigValue::Number(620));
        game.insert(
            "Path".into(),
            ConfigValue::Text("/games/portal2.exe".into()),
        );

        let config = default_global_config();
        let ini = build_launcher_ini(&game, &config, "/opt/sse", &|path: &str| windows(path), "");

        for section in [
            "[Launcher]",
            "[SmartSteamEmu]",
            "[Achievements]",
            "[SSEOverlay]",
            "[DirectPatch]",
            "[Debug]",
            "[DLC]",
            "[Networking]",
            "[PlayerManagement]",
        ] {
            assert!(ini.contains(section), "missing {section}");
        }
        assert!(ini.contains("AppId = 620"));
        assert!(ini.contains("Target = Z:\\games\\portal2.exe"));
        assert!(ini.contains("DisableOverlay = False"));
        assert!(ini.contains("OnlineMode = True"));
        assert!(ini.ends_with("\r\n"));
    }

    #[test]
    fn inherits_the_global_values() {
        let mut game = default_game_entry();
        game.insert("LowViolence".into(), ConfigValue::Number(INHERIT as i64));
        let mut config = default_global_config();
        config.insert("LowViolence".into(), ConfigValue::Flag(true));

        let ini = build_launcher_ini(&game, &config, "/opt/sse", &|p: &str| p.to_string(), "");
        assert!(ini.contains("LowViolence = True"));

        game.insert("LowViolence".into(), ConfigValue::Number(0));
        let ini = build_launcher_ini(&game, &config, "/opt/sse", &|p: &str| p.to_string(), "");
        assert!(ini.contains("LowViolence = False"));
    }

    #[test]
    fn encodes_utf16_with_a_bom() {
        let bytes = encode_utf16("abc");
        assert_eq!(&bytes[..2], &[0xff, 0xfe]);
        assert_eq!(&bytes[2..], &[b'a', 0, b'b', 0, b'c', 0]);
    }

    #[test]
    fn resolves_the_paths_like_the_windows_launcher() {
        // A relative path is combined with the folder of the emulator.
        assert_eq!(absolute_path("game.exe", "/opt/sse"), "/opt/sse/game.exe");
        // A path that starts with a backslash loses that backslash.
        assert_eq!(absolute_path("\\game.exe", "/opt/sse"), "/opt/sse/game.exe");
        // A path with a colon is a Windows path.
        assert_eq!(
            absolute_path("Z:\\games\\game.exe", "/opt/sse"),
            "Z:\\games\\game.exe"
        );
        // An absolute path is used as it is.
        assert_eq!(
            absolute_path("/games/game.exe", "/opt/sse"),
            "/games/game.exe"
        );
        // An empty path is the folder of the emulator.
        assert_eq!(absolute_path("", "/opt/sse"), "/opt/sse");
    }

    #[test]
    fn the_extra_command_line_has_no_separator() {
        let mut game = default_game_entry();
        game.insert("CommandLine".into(), ConfigValue::Text("-windowed".into()));

        let config = default_global_config();
        let ini = build_launcher_ini(
            &game,
            &config,
            "/opt/sse",
            &|path: &str| path.to_string(),
            "-dx11",
        );
        assert!(ini.contains("CommandLine = -windowed-dx11"), "{ini}");
    }

    #[test]
    fn the_chinese_languages_are_converted() {
        let mut game = default_game_entry();
        game.insert(
            "Language".into(),
            ConfigValue::Text("Simplified Chinese".into()),
        );

        let mut config = default_global_config();
        config.insert(
            "OverlayLanguage".into(),
            ConfigValue::Text("Traditional Chinese".into()),
        );

        let ini = build_launcher_ini(
            &game,
            &config,
            "/opt/sse",
            &|path: &str| path.to_string(),
            "",
        );
        assert!(ini.contains("Language = schinese"), "{ini}");
        assert!(ini.contains("Language = tchinese"), "{ini}");
    }
}
