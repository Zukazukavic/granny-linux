import type { AppSettings, GameEntry, GlobalConfig } from '@shared/types'
import { INHERIT } from '@shared/types'

/**
 * Mirrors `CConfig.LoadDefault(true)` from the SmartSteamEmu launcher so a
 * fresh profile behaves exactly like a fresh Windows installation.
 */
export function defaultGlobalConfig(): GlobalConfig {
  return {
    m_Apps: [],
    MasterServerAddress: ['188.40.40.201:27010'],
    BroadcastAddress: ['255.255.255.255'],
    BanList: [],
    SortBy: 'SortByName',
    GroupBy: 'GroupByNone',
    WindowSizeX: 0,
    WindowSizeY: 0,
    WindowPosX: -1,
    WindowPosY: -1,
    HideMissingShortcut: false,
    HideToTray: false,
    ParanoidMode: false,
    AvatarPath: 'avatar.png',
    PersonaName: 'AccountName',
    SteamIdGeneration: 'GenerateRandom',
    ManualSteamId: 0,
    Language: 'English',
    LowViolence: false,
    StorageOnAppdata: true,
    SeparateStorageByName: false,
    AutomaticallyJoinInvite: true,
    EnableHTTP: false,
    EnableInGameVoice: false,
    EnableLobbyFilter: true,
    DisableFriendList: false,
    DisableLeaderboard: false,
    SecuredServer: true,
    EnableVR: false,
    Offline: false,
    QuickJoinHotkey: 'SHIFT + TAB',
    EnableLog: false,
    CleanLog: true,
    MarkLogHotkey: 'CTRL + ALT + M',
    LogFilter: 'User Logged On',
    Minidump: true,
    ListenPort: 31313,
    MaximumPort: 10,
    DiscoveryInterval: 3,
    MaximumConnection: 200,
    AllowAnyoneConnect: true,
    AdminPass: '',
    EnableOverlay: true,
    EnableOnlinePlay: true,
    OverlayLanguage: '',
    OverlayScreenshotHotkey: 'F12',
    OnlineKey: ''
  }
}

/** Mirrors the `CApp` constructor of the SmartSteamEmu launcher. */
export function defaultGameEntry(): GameEntry {
  return {
    BroadcastAddress: [],
    DlcList: [],
    DirectPatchList: [],
    IconPath: '',
    GameName: '',
    Category: '',
    Path: '',
    CommandLine: '',
    StartIn: '',
    Persist: false,
    InjectDll: false,
    Use64Launcher: false,
    AvatarPath: '',
    PersonaName: '',
    AppId: 0,
    SteamIdGeneration: '',
    ManualSteamId: -1,
    Language: '',
    LowViolence: INHERIT,
    StorageOnAppdata: INHERIT,
    SeparateStorageByName: INHERIT,
    RemoteStoragePath: '',
    AutomaticallyJoinInvite: INHERIT,
    EnableHTTP: INHERIT,
    EnableInGameVoice: INHERIT,
    EnableLobbyFilter: INHERIT,
    DisableFriendList: INHERIT,
    DisableLeaderboard: INHERIT,
    SecuredServer: INHERIT,
    VR: INHERIT,
    QuickJoinHotkey: '',
    DisableGC: false,
    Offline: INHERIT,
    Extras: '',
    FailOnNonExistenceStats: false,
    ListenPort: -1,
    MaximumPort: -1,
    DiscoveryInterval: -1,
    MaximumConnection: -1,
    DefaultDlcSubscribed: true,
    EnableDebugLogging: INHERIT,
    EnableOverlay: INHERIT,
    EnableOnlinePlay: INHERIT,
    EnableHookRefCount: true,
    OnlineKey: ''
  }
}

export function defaultAppSettings(): AppSettings {
  return {
    theme: 'system',
    seedColor: 262,
    spatial: true,
    reducedMotion: false,
    runtime: {
      kind: 'auto',
      protonPath: '',
      winePath: '',
      winePrefix: '',
      compatDataPath: '',
      env: {},
      customCommand: ''
    },
    sseFolder: '',
    configPath: '',
    showLog: false,
    launchWithoutEmu: false
  }
}

/**
 * Merges a parsed (possibly partial / older) config with the defaults so that
 * missing elements from older SmartSteamEmu releases are filled in.
 */
export function normaliseGlobalConfig(input: Partial<GlobalConfig>): GlobalConfig {
  return { ...defaultGlobalConfig(), ...input }
}
