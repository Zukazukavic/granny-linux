/**
 * Shared data model.
 *
 * The `GlobalConfig` / `GameEntry` shapes mirror the C# classes of the
 * SmartSteamEmu launcher (CConfig / CApp) one-to-one so that the
 * `config.xml` written by this app can be read by the Windows launcher and
 * vice versa.  Do not rename fields here without updating `src/main/core/xml.ts`.
 */

/** Tri-state used by the per-game overrides: -1 = inherit, 0 = false, 1 = true. */
export const INHERIT = -1
export const OFF = 0
export const ON = 1

export type TriState = typeof INHERIT | typeof OFF | typeof ON

export interface DlcEntry {
  DlcId: string
  DlcName: string
  Disabled: boolean
}

export interface GameEntry {
  BroadcastAddress: string[]
  DlcList: DlcEntry[]
  DirectPatchList: string[]
  IconPath: string
  GameName: string
  Category: string
  Path: string
  CommandLine: string
  StartIn: string
  Persist: boolean
  InjectDll: boolean
  Use64Launcher: boolean
  AvatarPath: string
  PersonaName: string
  AppId: number
  SteamIdGeneration: string
  ManualSteamId: number
  Language: string
  LowViolence: number
  StorageOnAppdata: number
  SeparateStorageByName: number
  RemoteStoragePath: string
  AutomaticallyJoinInvite: number
  EnableHTTP: number
  EnableInGameVoice: number
  EnableLobbyFilter: number
  DisableFriendList: number
  DisableLeaderboard: number
  SecuredServer: number
  VR: number
  QuickJoinHotkey: string
  DisableGC: boolean
  Offline: number
  Extras: string
  FailOnNonExistenceStats: boolean
  ListenPort: number
  MaximumPort: number
  DiscoveryInterval: number
  MaximumConnection: number
  DefaultDlcSubscribed: boolean
  EnableDebugLogging: number
  EnableOverlay: number
  EnableOnlinePlay: number
  EnableHookRefCount: boolean
  OnlineKey: string
}

export type SortBy = 'SortByName' | 'SortByDateAdded'
export type GroupBy = 'GroupByNone' | 'GroupByType' | 'GroupByCategory'

export interface GlobalConfig {
  m_Apps: GameEntry[]
  MasterServerAddress: string[]
  BroadcastAddress: string[]
  BanList: string[]
  SortBy: SortBy
  GroupBy: GroupBy
  WindowSizeX: number
  WindowSizeY: number
  WindowPosX: number
  WindowPosY: number
  HideMissingShortcut: boolean
  HideToTray: boolean
  ParanoidMode: boolean
  AvatarPath: string
  PersonaName: string
  SteamIdGeneration: string
  ManualSteamId: number
  Language: string
  LowViolence: boolean
  StorageOnAppdata: boolean
  SeparateStorageByName: boolean
  AutomaticallyJoinInvite: boolean
  EnableHTTP: boolean
  EnableInGameVoice: boolean
  EnableLobbyFilter: boolean
  DisableFriendList: boolean
  DisableLeaderboard: boolean
  SecuredServer: boolean
  EnableVR: boolean
  Offline: boolean
  QuickJoinHotkey: string
  EnableLog: boolean
  CleanLog: boolean
  MarkLogHotkey: string
  LogFilter: string
  Minidump: boolean
  ListenPort: number
  MaximumPort: number
  DiscoveryInterval: number
  MaximumConnection: number
  AllowAnyoneConnect: boolean
  AdminPass: string
  EnableOverlay: boolean
  EnableOnlinePlay: boolean
  OverlayLanguage: string
  OverlayScreenshotHotkey: string
  OnlineKey: string
}

/** Runtime used to execute the Windows SmartSteamEmu binaries. */
export type RuntimeKind = 'auto' | 'proton' | 'wine' | 'custom'

export interface RuntimeConfig {
  kind: RuntimeKind
  /** Absolute path to a `proton` script (Proton 5/6/7/GE, Steam or standalone). */
  protonPath: string
  /** Absolute path to a `wine`/`wine64` binary. */
  winePath: string
  /** WINEPREFIX used for plain Wine runs. */
  winePrefix: string
  /** STEAM_COMPAT_DATA_PATH (the Proton prefix) used for Proton runs. */
  compatDataPath: string
  /** Extra environment variables passed to the runtime. */
  env: Record<string, string>
  /** Custom command template; `{exe}` and `{args}` are substituted. */
  customCommand: string
}

export type ThemeMode = 'system' | 'light' | 'dark'

export interface AppSettings {
  theme: ThemeMode
  /** Seed colour (0-360) driving the Material You palette. */
  seedColor: number
  /** Enable the layered "spatial" background treatment. */
  spatial: boolean
  /** Reduce motion / transparency for accessibility. */
  reducedMotion: boolean
  runtime: RuntimeConfig
  /** Folder that holds SmartSteamEmu.dll / SmartSteamLoader.exe. */
  sseFolder: string
  /** Path of config.xml (shared with the Windows launcher). */
  configPath: string
  /** Show the internal SSE log panel. */
  showLog: boolean
  /** Launch games without the emulator (plain Proton/Wine start). */
  launchWithoutEmu: boolean
}

export interface RuntimeInfo {
  kind: 'proton' | 'wine' | 'custom' | 'none'
  label: string
  path: string
  version: string
  usable: boolean
}

export interface SteamGame {
  appId: string
  name: string
  installPath: string
  libraryPath: string
  /** Best guess of the game executable. */
  exePath: string
  iconPath: string
  hasSteamApi: boolean
  hasSteamApi64: boolean
}

export interface SteamLibrary {
  steamRoot: string
  libraries: string[]
  games: SteamGame[]
}

export interface PayloadStatus {
  /** Where the SmartSteamEmu binaries were found. */
  source: 'bundled' | 'user' | 'missing'
  folder: string
  loader32: string
  loader64: string
  dll32: string
  dll64: string
  overlayLanguage: string
  complete: boolean
}

export interface SteamApiStatus {
  path: string
  exists: boolean
  /** True when a certificate signed by Valve was found. */
  signed: boolean
  /** Certificate subjects that were found inside the file. */
  signers: string[]
  sha256: string
  size: number
  error?: string
}

export interface LaunchOptions {
  /** Extra command line arguments appended to the game. */
  extraArgs?: string
  /** Skip the emulator and start the game directly. */
  withoutEmu?: boolean
}

export interface LaunchResult {
  ok: boolean
  message: string
  command?: string
  pid?: number
}

export interface AppState {
  config: GlobalConfig
  settings: AppSettings
  payload: PayloadStatus
  runtimes: RuntimeInfo[]
  steam: SteamLibrary | null
  /** Absolute path of the config.xml in use. */
  configPath: string
  /** Directory of the user writable SSE install. */
  sseFolder: string
  logLines: string[]
}
