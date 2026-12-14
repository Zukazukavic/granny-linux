import fs from 'node:fs'
import path from 'node:path'
import type { SteamGame, SteamLibrary } from '@shared/types'
import { parseVdf, vdfString } from './vdf'
import { findSteamRoot } from './runtime'

/**
 * Discovery of the locally installed Steam games.
 *
 * Knowing the AppID, the install directory and the presence of the original
 * `steam_api.dll` removes most of the manual work: the SmartSteamEmu launcher
 * only needs a target executable and an AppID to do its job.
 */

function readFileSafe(file: string): string | null {
  try {
    return fs.readFileSync(file, 'utf8')
  } catch {
    return null
  }
}

function exists(file: string): boolean {
  try {
    fs.accessSync(file, fs.constants.F_OK)
    return true
  } catch {
    return false
  }
}

/** Extracts the library folders from `libraryfolders.vdf`. */
export function readLibraryFolders(steamRoot: string): string[] {
  const libraries: string[] = [steamRoot]
  const vdfPath = path.join(steamRoot, 'steamapps', 'libraryfolders.vdf')
  const content = readFileSafe(vdfPath)
  if (!content) return libraries

  const parsed = parseVdf(content)
  const root = (parsed.libraryfolders as Record<string, unknown>) ?? {}

  const entries: string[] = []
  // Legacy layout: "0" { "path" "..." }
  for (const value of Object.values(root)) {
    if (value && typeof value === 'object') {
      const libPath = vdfString(value as Record<string, never>, 'path')
      if (libPath) entries.push(libPath)
    }
  }
  // New layout: "paths" { "0" { "path" "..." } }
  const paths = (root.paths as Record<string, unknown>) ?? undefined
  if (paths && typeof paths === 'object') {
    for (const value of Object.values(paths)) {
      if (value && typeof value === 'object') {
        const libPath = vdfString(value as Record<string, never>, 'path')
        if (libPath) entries.push(libPath)
      }
    }
  }

  for (const entry of entries) {
    const resolved = path.resolve(entry)
    if (!libraries.includes(resolved)) libraries.push(resolved)
  }
  return libraries
}

/** Executables that are never the game itself. */
const IGNORED_EXECUTABLES = [
  'crashreportclient',
  'crashhandler',
  'unins',
  'uninstall',
  'steam_api',
  'steamclient',
  'gameoverlayui',
  'steamworks',
  'easyanticheat',
  'battleye',
  'eaclauncher',
  'bootstrapper',
  'launcher',
  'updater',
  'config',
  'setup',
  'install'
]

function pickExecutable(folder: string): string {
  let entries: string[]
  try {
    entries = fs.readdirSync(folder)
  } catch {
    return ''
  }

  const executables = entries.filter((entry) => entry.toLowerCase().endsWith('.exe'))
  const preferred = executables.filter((entry) => {
    const base = path.basename(entry, '.exe').toLowerCase()
    return !IGNORED_EXECUTABLES.some((ignored) => base === ignored || base.endsWith(ignored))
  })

  const pool = preferred.length > 0 ? preferred : executables
  if (pool.length === 0) return ''

  // Prefer an executable that shares the name of the install folder.
  const folderName = path.basename(folder).toLowerCase()
  const exact = pool.find((entry) => path.basename(entry, '.exe').toLowerCase() === folderName)
  if (exact) return path.join(folder, exact)

  return path.join(folder, pool[0])
}

function findIcon(library: string, appId: string): string {
  const cache = path.join(library, 'steamapps', 'appcache', 'librarycache')
  const candidates = [
    `${appId}_icon.jpg`,
    `${appId}_iconv2.jpg`,
    `${appId}_logo.png`,
    `${appId}_icon.png`
  ]
  for (const candidate of candidates) {
    const full = path.join(cache, candidate)
    if (exists(full)) return full
  }
  return ''
}

/** Reads the app manifests of a library and returns the installed games. */
export function readLibraryGames(library: string): SteamGame[] {
  const steamapps = path.join(library, 'steamapps')
  let manifests: string[]
  try {
    manifests = fs.readdirSync(steamapps).filter((entry) => entry.startsWith('appmanifest_'))
  } catch {
    return []
  }

  const games: SteamGame[] = []

  for (const manifest of manifests) {
    const content = readFileSafe(path.join(steamapps, manifest))
    if (!content) continue

    const parsed = parseVdf(content)
    const state = (parsed.AppState as Record<string, never>) ?? {}
    const appId = vdfString(state, 'appid')
    if (!appId) continue

    const name = vdfString(state, 'name') || `App ${appId}`
    const installDir = vdfString(state, 'installdir')
    const installPath = installDir ? path.join(steamapps, 'common', installDir) : ''
    if (!installPath || !exists(installPath)) continue

    const exePath = pickExecutable(installPath)
    if (!exePath) continue

    games.push({
      appId,
      name,
      installPath,
      libraryPath: library,
      exePath,
      iconPath: findIcon(library, appId),
      hasSteamApi: exists(path.join(installPath, 'steam_api.dll')),
      hasSteamApi64: exists(path.join(installPath, 'steam_api64.dll'))
    })
  }

  return games
}

/** Collects every Steam library and the games installed in them. */
export function scanSteam(steamRoot?: string | null): SteamLibrary | null {
  const root = steamRoot ?? findSteamRoot()
  if (!root) return null

  const libraries = readLibraryFolders(root)
  const games: SteamGame[] = []
  const seen = new Set<string>()

  for (const library of libraries) {
    for (const game of readLibraryGames(library)) {
      if (seen.has(game.appId)) continue
      seen.add(game.appId)
      games.push(game)
    }
  }

  games.sort((a, b) => a.name.localeCompare(b.name))

  return { steamRoot: root, libraries, games }
}
