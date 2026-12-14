import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import type { PayloadStatus } from '@shared/types'

/**
 * Filesystem layout.
 *
 *   ~/.config/sse-linux/config.xml    – shared with the Windows launcher
 *   ~/.config/sse-linux/settings.json  – Linux specific settings
 *   ~/.local/share/sse-linux/SmartSteamEmu/  – writable copy of the emulator
 *   ~/.local/share/sse-linux/logs/     – launcher logs
 *
 * The emulator folder has to be writable: the loader writes `SmartSteamEmu.log`,
 * the save games and the avatar into it, which is impossible inside the
 * read-only AppImage mount.
 */

export interface AppPaths {
  /** Directory that holds `config.xml` and `settings.json`. */
  configDir: string
  /** Directory that holds the writable SmartSteamEmu copy and the logs. */
  dataDir: string
  /** The SmartSteamEmu folder (loader + emulator DLLs). */
  sseFolder: string
  configPath: string
  settingsPath: string
  logDir: string
}

function homeDir(): string {
  return process.env.HOME || os.homedir()
}

function xdg(envName: string, fallback: string): string {
  const value = process.env[envName]
  if (value && value.trim()) return value
  return path.join(homeDir(), fallback)
}

export function resolveAppPaths(overrides?: { configDir?: string; dataDir?: string }): AppPaths {
  const configDir = overrides?.configDir ?? path.join(xdg('XDG_CONFIG_HOME', '.config'), 'sse-linux')
  const dataDir = overrides?.dataDir ?? path.join(xdg('XDG_DATA_HOME', '.local/share'), 'sse-linux')
  return {
    configDir,
    dataDir,
    sseFolder: path.join(dataDir, 'SmartSteamEmu'),
    configPath: path.join(configDir, 'config.xml'),
    settingsPath: path.join(configDir, 'settings.json'),
    logDir: path.join(dataDir, 'logs')
  }
}

export function ensureDir(dir: string): void {
  fs.mkdirSync(dir, { recursive: true })
}

function exists(file: string): boolean {
  try {
    fs.accessSync(file, fs.constants.F_OK)
    return true
  } catch {
    return false
  }
}

export interface PayloadLookup {
  /** Folder configured by the user (wins over everything else). */
  userFolder?: string
  /** Folder shipped with the application (read-only). */
  bundledFolder?: string
}

export interface PayloadFiles {
  folder: string
  loader32: string
  loader64: string
  dll32: string
  dll64: string
  overlayLanguage: string
  complete: boolean
}

function inspect(folder: string): PayloadFiles {
  const loader32 = path.join(folder, 'SmartSteamLoader.exe')
  const loader64 = path.join(folder, 'SmartSteamLoader_x64.exe')
  const dll32 = path.join(folder, 'SmartSteamEmu.dll')
  const dll64 = path.join(folder, 'SmartSteamEmu64.dll')
  const overlayLanguage = path.join(folder, 'SmartSteamEmu', 'Plugins', 'SSEOverlay', 'Language.ini')
  return {
    folder,
    loader32,
    loader64,
    dll32,
    dll64,
    overlayLanguage,
    complete: exists(loader32) && exists(dll32) && exists(dll64)
  }
}

/** Finds the SmartSteamEmu binaries in the user folder or in the bundle. */
export function locatePayload(lookup: PayloadLookup): { status: PayloadStatus; files: PayloadFiles | null } {
  const candidates: Array<{ folder: string; source: PayloadStatus['source'] }> = []
  if (lookup.userFolder) candidates.push({ folder: lookup.userFolder, source: 'user' })
  if (lookup.bundledFolder) candidates.push({ folder: lookup.bundledFolder, source: 'bundled' })

  for (const candidate of candidates) {
    const files = inspect(candidate.folder)
    if (files.complete) {
      return {
        files,
        status: {
          source: candidate.source,
          folder: files.folder,
          loader32: files.loader32,
          loader64: files.loader64,
          dll32: files.dll32,
          dll64: files.dll64,
          overlayLanguage: files.overlayLanguage,
          complete: true
        }
      }
    }
  }

  const fallback = candidates[0]
  const files = fallback ? inspect(fallback.folder) : null
  return {
    files: files?.complete ? files : null,
    status: {
      source: 'missing',
      folder: files?.folder ?? '',
      loader32: files?.loader32 ?? '',
      loader64: files?.loader64 ?? '',
      dll32: files?.dll32 ?? '',
      dll64: files?.dll64 ?? '',
      overlayLanguage: files?.overlayLanguage ?? '',
      complete: false
    }
  }
}

/** Recursively copies a directory tree, preserving the executable bit. */
export function copyTree(from: string, to: string): void {
  fs.cpSync(from, to, { recursive: true, force: true, preserveTimestamps: true })
}

/**
 * Makes sure a writable SmartSteamEmu folder exists.
 *
 * When the application ships the emulator binaries they are copied into the
 * user data directory on first run, because the AppImage mount is read-only
 * and the loader needs to write logs and save data next to its DLLs.
 */
export function ensureWritableSseFolder(
  paths: AppPaths,
  bundledFolder?: string
): { folder: string; copied: boolean } {
  ensureDir(paths.dataDir)
  const target = paths.sseFolder

  if (exists(path.join(target, 'SmartSteamEmu.dll'))) {
    return { folder: target, copied: false }
  }

  if (bundledFolder && exists(path.join(bundledFolder, 'SmartSteamEmu.dll'))) {
    copyTree(bundledFolder, target)
    return { folder: target, copied: true }
  }

  ensureDir(target)
  return { folder: target, copied: false }
}
