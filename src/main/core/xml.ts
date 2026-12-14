import { XMLParser } from 'fast-xml-parser'
import type { DlcEntry, GameEntry, GlobalConfig } from '@shared/types'
import { defaultGameEntry, defaultGlobalConfig } from './defaults'

/**
 * `config.xml` writer/reader.
 *
 * The output is byte-compatible with the `XmlSerializer` of the Windows
 * SmartSteamEmu launcher (`CConfig` / `CApp`):
 *
 *   - root element `Config` with the `xsd`/`xsi` namespace declarations
 *   - 2 space indentation, `\r\n` line endings, `<Empty />` for empty nodes
 *   - `List<string>` members are wrapped and use `<string>` items
 *   - `[XmlElement("AppList")] List<CApp>` is a *repeating* element, i.e. one
 *     `<AppList>` element per game (no wrapper, no `<CApp>` item name)
 *   - `KVDlc` items are `<Dlc>` elements because of its `XmlType("Dlc")`
 *   - booleans are written as `true` / `false`, enums by name
 */

const NEWLINE = '\r\n'

export function escapeXmlText(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
}

/** .NET writes invalid XML 1.0 characters as numeric references. */
function sanitizeText(value: string): string {
  let out = ''
  for (const ch of value) {
    const code = ch.codePointAt(0) as number
    const ok =
      code === 0x09 ||
      code === 0x0a ||
      code === 0x0d ||
      (code >= 0x20 && code <= 0xd7ff) ||
      (code >= 0xe000 && code <= 0xfffd) ||
      (code >= 0x10000 && code <= 0x10ffff)
    out += ok ? ch : `&#x${code.toString(16).toUpperCase()};`
  }
  return out
}

class XmlWriter {
  private readonly lines: string[] = []
  /** Current indentation level. */
  depth = 0

  constructor(private readonly newline = NEWLINE) {}

  private indent(): string {
    return '  '.repeat(this.depth)
  }

  raw(line: string): void {
    this.lines.push(line)
  }

  open(name: string, attrs = ''): void {
    this.lines.push(`${this.indent()}<${name}${attrs}>`)
    this.depth++
  }

  close(name: string): void {
    this.depth--
    this.lines.push(`${this.indent()}</${name}>`)
  }

  /** Writes `<name />` – used for empty collections and empty strings. */
  empty(name: string): void {
    this.lines.push(`${this.indent()}<${name} />`)
  }

  /** Writes `<name>value</name>` on a single line. */
  leaf(name: string, value: string): void {
    this.lines.push(`${this.indent()}<${name}>${escapeXmlText(sanitizeText(value))}</${name}>`)
  }

  /** Writes a list of strings wrapped in `<name><string>..</string></name>`. */
  stringList(name: string, values: string[]): void {
    if (!values || values.length === 0) {
      this.empty(name)
      return
    }
    this.open(name)
    for (const value of values) {
      this.leaf('string', value)
    }
    this.close(name)
  }

  toString(): string {
    return this.lines.join(this.newline)
  }
}

function boolText(value: boolean): string {
  return value ? 'true' : 'false'
}

function writeDlcList(w: XmlWriter, list: DlcEntry[]): void {
  if (!list || list.length === 0) {
    w.empty('DlcList')
    return
  }
  w.open('DlcList')
  for (const dlc of list) {
    w.open('Dlc')
    w.leaf('DlcId', dlc.DlcId ?? '')
    w.leaf('DlcName', dlc.DlcName ?? '')
    w.leaf('Disabled', boolText(!!dlc.Disabled))
    w.close('Dlc')
  }
  w.close('DlcList')
}

/**
 * Writes a single `<AppList>` element.
 *
 * Member order mirrors the declaration order of the `CApp` class: the three
 * public fields first, then the properties.
 */
function writeApp(w: XmlWriter, app: GameEntry): void {
  w.open('AppList')
  w.stringList('BroadcastAddress', app.BroadcastAddress)
  writeDlcList(w, app.DlcList)
  w.stringList('DirectPatchList', app.DirectPatchList)
  w.leaf('IconPath', app.IconPath ?? '')
  w.leaf('GameName', app.GameName ?? '')
  w.leaf('Category', app.Category ?? '')
  w.leaf('Path', app.Path ?? '')
  w.leaf('CommandLine', app.CommandLine ?? '')
  w.leaf('StartIn', app.StartIn ?? '')
  w.leaf('Persist', boolText(!!app.Persist))
  w.leaf('InjectDll', boolText(!!app.InjectDll))
  w.leaf('Use64Launcher', boolText(!!app.Use64Launcher))
  w.leaf('AvatarPath', app.AvatarPath ?? '')
  w.leaf('PersonaName', app.PersonaName ?? '')
  w.leaf('AppId', String(app.AppId ?? 0))
  w.leaf('SteamIdGeneration', app.SteamIdGeneration ?? '')
  w.leaf('ManualSteamId', String(app.ManualSteamId ?? -1))
  w.leaf('Language', app.Language ?? '')
  w.leaf('LowViolence', String(app.LowViolence ?? -1))
  w.leaf('StorageOnAppdata', String(app.StorageOnAppdata ?? -1))
  w.leaf('SeparateStorageByName', String(app.SeparateStorageByName ?? -1))
  w.leaf('RemoteStoragePath', app.RemoteStoragePath ?? '')
  w.leaf('AutomaticallyJoinInvite', String(app.AutomaticallyJoinInvite ?? -1))
  w.leaf('EnableHTTP', String(app.EnableHTTP ?? -1))
  w.leaf('EnableInGameVoice', String(app.EnableInGameVoice ?? -1))
  w.leaf('EnableLobbyFilter', String(app.EnableLobbyFilter ?? -1))
  w.leaf('DisableFriendList', String(app.DisableFriendList ?? -1))
  w.leaf('DisableLeaderboard', String(app.DisableLeaderboard ?? -1))
  w.leaf('SecuredServer', String(app.SecuredServer ?? -1))
  w.leaf('VR', String(app.VR ?? -1))
  w.leaf('QuickJoinHotkey', app.QuickJoinHotkey ?? '')
  w.leaf('DisableGC', boolText(!!app.DisableGC))
  w.leaf('Offline', String(app.Offline ?? -1))
  w.leaf('Extras', app.Extras ?? '')
  w.leaf('FailOnNonExistenceStats', boolText(!!app.FailOnNonExistenceStats))
  w.leaf('ListenPort', String(app.ListenPort ?? -1))
  w.leaf('MaximumPort', String(app.MaximumPort ?? -1))
  w.leaf('DiscoveryInterval', String(app.DiscoveryInterval ?? -1))
  w.leaf('MaximumConnection', String(app.MaximumConnection ?? -1))
  w.leaf('DefaultDlcSubscribed', boolText(!!app.DefaultDlcSubscribed))
  w.leaf('EnableDebugLogging', String(app.EnableDebugLogging ?? -1))
  w.leaf('EnableOverlay', String(app.EnableOverlay ?? -1))
  w.leaf('EnableOnlinePlay', String(app.EnableOnlinePlay ?? -1))
  w.leaf('EnableHookRefCount', boolText(!!app.EnableHookRefCount))
  w.leaf('OnlineKey', app.OnlineKey ?? '')
  w.close('AppList')
}

/** Serialises the configuration into the SmartSteamEmu `config.xml` format. */
export function serialiseConfig(config: GlobalConfig): string {
  const w = new XmlWriter()
  w.raw('<?xml version="1.0" encoding="utf-8"?>')
  w.raw(
    '<Config xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">'
  )
  w.depth = 1

  for (const app of config.m_Apps ?? []) {
    writeApp(w, app)
  }

  w.stringList('MasterServerAddress', config.MasterServerAddress)
  w.stringList('BroadcastAddress', config.BroadcastAddress)
  w.stringList('BanList', config.BanList)
  w.leaf('SortBy', config.SortBy)
  w.leaf('GroupBy', config.GroupBy)
  w.leaf('WindowSizeX', String(config.WindowSizeX))
  w.leaf('WindowSizeY', String(config.WindowSizeY))
  w.leaf('WindowPosX', String(config.WindowPosX))
  w.leaf('WindowPosY', String(config.WindowPosY))
  w.leaf('HideMissingShortcut', boolText(config.HideMissingShortcut))
  w.leaf('HideToTray', boolText(config.HideToTray))
  w.leaf('ParanoidMode', boolText(config.ParanoidMode))
  w.leaf('AvatarPath', config.AvatarPath)
  w.leaf('PersonaName', config.PersonaName)
  w.leaf('SteamIdGeneration', config.SteamIdGeneration)
  w.leaf('ManualSteamId', String(config.ManualSteamId))
  w.leaf('Language', config.Language)
  w.leaf('LowViolence', boolText(config.LowViolence))
  w.leaf('StorageOnAppdata', boolText(config.StorageOnAppdata))
  w.leaf('SeparateStorageByName', boolText(config.SeparateStorageByName))
  w.leaf('AutomaticallyJoinInvite', boolText(config.AutomaticallyJoinInvite))
  w.leaf('EnableHTTP', boolText(config.EnableHTTP))
  w.leaf('EnableInGameVoice', boolText(config.EnableInGameVoice))
  w.leaf('EnableLobbyFilter', boolText(config.EnableLobbyFilter))
  w.leaf('DisableFriendList', boolText(config.DisableFriendList))
  w.leaf('DisableLeaderboard', boolText(config.DisableLeaderboard))
  w.leaf('SecuredServer', boolText(config.SecuredServer))
  w.leaf('EnableVR', boolText(config.EnableVR))
  w.leaf('Offline', boolText(config.Offline))
  w.leaf('QuickJoinHotkey', config.QuickJoinHotkey)
  w.leaf('EnableLog', boolText(config.EnableLog))
  w.leaf('CleanLog', boolText(config.CleanLog))
  w.leaf('MarkLogHotkey', config.MarkLogHotkey)
  w.leaf('LogFilter', config.LogFilter)
  w.leaf('Minidump', boolText(config.Minidump))
  w.leaf('ListenPort', String(config.ListenPort))
  w.leaf('MaximumPort', String(config.MaximumPort))
  w.leaf('DiscoveryInterval', String(config.DiscoveryInterval))
  w.leaf('MaximumConnection', String(config.MaximumConnection))
  w.leaf('AllowAnyoneConnect', boolText(config.AllowAnyoneConnect))
  w.leaf('AdminPass', config.AdminPass)
  w.leaf('EnableOverlay', boolText(config.EnableOverlay))
  w.leaf('EnableOnlinePlay', boolText(config.EnableOnlinePlay))
  w.leaf('OverlayLanguage', config.OverlayLanguage)
  w.leaf('OverlayScreenshotHotkey', config.OverlayScreenshotHotkey)
  w.leaf('OnlineKey', config.OnlineKey)
  w.depth = 0
  w.raw('</Config>')
  return w.toString()
}

/* ------------------------------------------------------------------ parsing */

const parser = new XMLParser({
  ignoreAttributes: true,
  parseTagValue: false,
  trimValues: true,
  processEntities: true,
  htmlEntities: true,
  isArray: (_name: string, jpath: string): boolean => {
    // The item elements are the ones that have to become arrays – the
    // wrapper element (`<MasterServerAddress>`) stays an object.
    const paths = [
      'Config.MasterServerAddress.string',
      'Config.BroadcastAddress.string',
      'Config.BanList.string',
      'Config.AppList',
      'Config.AppList.BroadcastAddress.string',
      'Config.AppList.DlcList.Dlc',
      'Config.AppList.DirectPatchList.string'
    ]
    return paths.includes(jpath)
  }
})

type Raw = Record<string, unknown>

function asRecord(value: unknown): Raw {
  if (value && typeof value === 'object' && !Array.isArray(value)) return value as Raw
  return {}
}

function str(value: unknown, fallback = ''): string {
  if (value === undefined || value === null) return fallback
  if (typeof value === 'object') return fallback
  return String(value)
}

function num(value: unknown, fallback: number): number {
  if (value === undefined || value === null || value === '') return fallback
  const parsed = Number(String(value).trim())
  return Number.isFinite(parsed) ? parsed : fallback
}

function bool(value: unknown, fallback: boolean): boolean {
  if (value === undefined || value === null || value === '') return fallback
  const text = String(value).trim().toLowerCase()
  if (text === 'true' || text === '1') return true
  if (text === 'false' || text === '0') return false
  return fallback
}

/**
 * Reads a `<name><string>…</string></name>` list.
 *
 * Depending on the document the value is either the array of items or an
 * object with the item element as key.
 */
function stringArray(value: unknown): string[] {
  if (value === undefined || value === null) return []

  let items: unknown[] = []
  if (Array.isArray(value)) {
    items = value
  } else if (typeof value === 'object') {
    const record = value as Record<string, unknown>
    const inner = record.string ?? record.Dlc
    if (inner === undefined) return []
    items = Array.isArray(inner) ? inner : [inner]
  } else {
    items = [value]
  }

  return items.map((item) => str(item)).filter((item) => item.length > 0)
}

function parseDlcList(value: unknown): DlcEntry[] {
  let entries: unknown[] = []
  if (Array.isArray(value)) {
    entries = value
  } else if (value && typeof value === 'object') {
    const inner = (value as Record<string, unknown>).Dlc
    if (inner === undefined) return []
    entries = Array.isArray(inner) ? inner : [inner]
  }

  return entries.map((entry) => {
    const raw = asRecord(entry)
    return {
      DlcId: str(raw.DlcId),
      DlcName: str(raw.DlcName),
      Disabled: bool(raw.Disabled, false)
    }
  })
}

function parseApp(value: unknown): GameEntry {
  const raw = asRecord(value)
  const d = defaultGameEntry()
  return {
    BroadcastAddress: stringArray(raw.BroadcastAddress),
    DlcList: parseDlcList(raw.DlcList),
    DirectPatchList: stringArray(raw.DirectPatchList),
    IconPath: str(raw.IconPath, d.IconPath),
    GameName: str(raw.GameName, d.GameName),
    Category: str(raw.Category, d.Category),
    Path: str(raw.Path, d.Path),
    CommandLine: str(raw.CommandLine, d.CommandLine),
    StartIn: str(raw.StartIn, d.StartIn),
    Persist: bool(raw.Persist, d.Persist),
    InjectDll: bool(raw.InjectDll, d.InjectDll),
    Use64Launcher: bool(raw.Use64Launcher, d.Use64Launcher),
    AvatarPath: str(raw.AvatarPath, d.AvatarPath),
    PersonaName: str(raw.PersonaName, d.PersonaName),
    AppId: num(raw.AppId, d.AppId),
    SteamIdGeneration: str(raw.SteamIdGeneration, d.SteamIdGeneration),
    ManualSteamId: num(raw.ManualSteamId, d.ManualSteamId),
    Language: str(raw.Language, d.Language),
    LowViolence: num(raw.LowViolence, d.LowViolence),
    StorageOnAppdata: num(raw.StorageOnAppdata, d.StorageOnAppdata),
    SeparateStorageByName: num(raw.SeparateStorageByName, d.SeparateStorageByName),
    RemoteStoragePath: str(raw.RemoteStoragePath, d.RemoteStoragePath),
    AutomaticallyJoinInvite: num(raw.AutomaticallyJoinInvite, d.AutomaticallyJoinInvite),
    EnableHTTP: num(raw.EnableHTTP, d.EnableHTTP),
    EnableInGameVoice: num(raw.EnableInGameVoice, d.EnableInGameVoice),
    EnableLobbyFilter: num(raw.EnableLobbyFilter, d.EnableLobbyFilter),
    DisableFriendList: num(raw.DisableFriendList, d.DisableFriendList),
    DisableLeaderboard: num(raw.DisableLeaderboard, d.DisableLeaderboard),
    SecuredServer: num(raw.SecuredServer, d.SecuredServer),
    VR: num(raw.VR, d.VR),
    QuickJoinHotkey: str(raw.QuickJoinHotkey, d.QuickJoinHotkey),
    DisableGC: bool(raw.DisableGC, d.DisableGC),
    Offline: num(raw.Offline, d.Offline),
    Extras: str(raw.Extras, d.Extras),
    FailOnNonExistenceStats: bool(raw.FailOnNonExistenceStats, d.FailOnNonExistenceStats),
    ListenPort: num(raw.ListenPort, d.ListenPort),
    MaximumPort: num(raw.MaximumPort, d.MaximumPort),
    DiscoveryInterval: num(raw.DiscoveryInterval, d.DiscoveryInterval),
    MaximumConnection: num(raw.MaximumConnection, d.MaximumConnection),
    DefaultDlcSubscribed: bool(raw.DefaultDlcSubscribed, d.DefaultDlcSubscribed),
    EnableDebugLogging: num(raw.EnableDebugLogging, d.EnableDebugLogging),
    EnableOverlay: num(raw.EnableOverlay, d.EnableOverlay),
    EnableOnlinePlay: num(raw.EnableOnlinePlay, d.EnableOnlinePlay),
    EnableHookRefCount: bool(raw.EnableHookRefCount, d.EnableHookRefCount),
    OnlineKey: str(raw.OnlineKey, d.OnlineKey)
  }
}

/**
 * Parses a `config.xml`. Unknown elements are ignored and missing elements
 * fall back to the defaults, so configuration files written by older or newer
 * SmartSteamEmu releases can still be imported.
 */
export function parseConfig(xml: string): GlobalConfig {
  const defaults = defaultGlobalConfig()
  let parsed: Raw = {}
  try {
    parsed = asRecord(parser.parse(xml)?.Config)
  } catch {
    return defaults
  }

  const appsRaw = parsed.AppList
  const apps = Array.isArray(appsRaw) ? appsRaw.map(parseApp) : []

  return {
    m_Apps: apps,
    MasterServerAddress:
      parsed.MasterServerAddress === undefined
        ? defaults.MasterServerAddress
        : stringArray(parsed.MasterServerAddress),
    BroadcastAddress:
      parsed.BroadcastAddress === undefined
        ? defaults.BroadcastAddress
        : stringArray(parsed.BroadcastAddress),
    BanList: parsed.BanList === undefined ? defaults.BanList : stringArray(parsed.BanList),
    SortBy: (str(parsed.SortBy, defaults.SortBy) as GlobalConfig['SortBy']) || defaults.SortBy,
    GroupBy: (str(parsed.GroupBy, defaults.GroupBy) as GlobalConfig['GroupBy']) || defaults.GroupBy,
    WindowSizeX: num(parsed.WindowSizeX, defaults.WindowSizeX),
    WindowSizeY: num(parsed.WindowSizeY, defaults.WindowSizeY),
    WindowPosX: num(parsed.WindowPosX, defaults.WindowPosX),
    WindowPosY: num(parsed.WindowPosY, defaults.WindowPosY),
    HideMissingShortcut: bool(parsed.HideMissingShortcut, defaults.HideMissingShortcut),
    HideToTray: bool(parsed.HideToTray, defaults.HideToTray),
    ParanoidMode: bool(parsed.ParanoidMode, defaults.ParanoidMode),
    AvatarPath: str(parsed.AvatarPath, defaults.AvatarPath),
    PersonaName: str(parsed.PersonaName, defaults.PersonaName),
    SteamIdGeneration: str(parsed.SteamIdGeneration, defaults.SteamIdGeneration),
    ManualSteamId: num(parsed.ManualSteamId, defaults.ManualSteamId),
    Language: str(parsed.Language, defaults.Language),
    LowViolence: bool(parsed.LowViolence, defaults.LowViolence),
    StorageOnAppdata: bool(parsed.StorageOnAppdata, defaults.StorageOnAppdata),
    SeparateStorageByName: bool(parsed.SeparateStorageByName, defaults.SeparateStorageByName),
    AutomaticallyJoinInvite: bool(parsed.AutomaticallyJoinInvite, defaults.AutomaticallyJoinInvite),
    EnableHTTP: bool(parsed.EnableHTTP, defaults.EnableHTTP),
    EnableInGameVoice: bool(parsed.EnableInGameVoice, defaults.EnableInGameVoice),
    EnableLobbyFilter: bool(parsed.EnableLobbyFilter, defaults.EnableLobbyFilter),
    DisableFriendList: bool(parsed.DisableFriendList, defaults.DisableFriendList),
    DisableLeaderboard: bool(parsed.DisableLeaderboard, defaults.DisableLeaderboard),
    SecuredServer: bool(parsed.SecuredServer, defaults.SecuredServer),
    EnableVR: bool(parsed.EnableVR, defaults.EnableVR),
    Offline: bool(parsed.Offline, defaults.Offline),
    QuickJoinHotkey: str(parsed.QuickJoinHotkey, defaults.QuickJoinHotkey),
    EnableLog: bool(parsed.EnableLog, defaults.EnableLog),
    CleanLog: bool(parsed.CleanLog, defaults.CleanLog),
    MarkLogHotkey: str(parsed.MarkLogHotkey, defaults.MarkLogHotkey),
    LogFilter: str(parsed.LogFilter, defaults.LogFilter),
    Minidump: bool(parsed.Minidump, defaults.Minidump),
    ListenPort: num(parsed.ListenPort, defaults.ListenPort),
    MaximumPort: num(parsed.MaximumPort, defaults.MaximumPort),
    DiscoveryInterval: num(parsed.DiscoveryInterval, defaults.DiscoveryInterval),
    MaximumConnection: num(parsed.MaximumConnection, defaults.MaximumConnection),
    AllowAnyoneConnect: bool(parsed.AllowAnyoneConnect, defaults.AllowAnyoneConnect),
    AdminPass: str(parsed.AdminPass, defaults.AdminPass),
    EnableOverlay: bool(parsed.EnableOverlay, defaults.EnableOverlay),
    EnableOnlinePlay: bool(parsed.EnableOnlinePlay, defaults.EnableOnlinePlay),
    OverlayLanguage: str(parsed.OverlayLanguage, defaults.OverlayLanguage),
    OverlayScreenshotHotkey: str(parsed.OverlayScreenshotHotkey, defaults.OverlayScreenshotHotkey),
    OnlineKey: str(parsed.OnlineKey, defaults.OnlineKey)
  }
}
