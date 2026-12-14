import type { GameEntry } from '@shared/types'

/** A blank game entry used when adding a new game (mirrors the C# `CApp` ctor). */
export function emptyGame(): GameEntry {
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
    LowViolence: -1,
    StorageOnAppdata: -1,
    SeparateStorageByName: -1,
    RemoteStoragePath: '',
    AutomaticallyJoinInvite: -1,
    EnableHTTP: -1,
    EnableInGameVoice: -1,
    EnableLobbyFilter: -1,
    DisableFriendList: -1,
    DisableLeaderboard: -1,
    SecuredServer: -1,
    VR: -1,
    QuickJoinHotkey: '',
    DisableGC: false,
    Offline: -1,
    Extras: '',
    FailOnNonExistenceStats: false,
    ListenPort: -1,
    MaximumPort: -1,
    DiscoveryInterval: -1,
    MaximumConnection: -1,
    DefaultDlcSubscribed: true,
    EnableDebugLogging: -1,
    EnableOverlay: -1,
    EnableOnlinePlay: -1,
    EnableHookRefCount: true,
    OnlineKey: ''
  }
}

/** Language list offered by the launcher (matches the Windows dropdown). */
export const GAME_LANGUAGES = [
  'English',
  'German',
  'French',
  'Italian',
  'Spanish',
  'Russian',
  'Polish',
  'Portuguese',
  'Simplified Chinese',
  'Traditional Chinese',
  'Japanese',
  'Korean',
  'Turkish',
  'Dutch',
  'Swedish'
]

export const STEAM_ID_MODES = ['Static', 'Random', 'PersonaName', 'ip', 'GenerateRandom', 'Manual']
