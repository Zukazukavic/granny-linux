import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFile } from 'node:child_process'
import type { RuntimeConfig, RuntimeInfo } from '@shared/types'
import { PathMapper } from './winpath'

/**
 * Wine / Proton integration.
 *
 * The SmartSteamEmu loader is a Windows executable, therefore it has to be run
 * through a Windows compatibility layer.  Proton is preferred because it ships
 * a modern Wine build with DXVK, but plain Wine works as well.
 */

export interface RuntimeCandidate extends RuntimeInfo {
  /** Stable identifier, e.g. `proton:/path/to/proton`. */
  id: string
  /** Directory of the Proton installation (for `files/bin/wine`). */
  baseDir: string
  /** Version string reported by the runtime. */
  detail: string
}

function exists(file: string): boolean {
  try {
    fs.accessSync(file, fs.constants.F_OK)
    return true
  } catch {
    return false
  }
}

function isExecutable(file: string): boolean {
  try {
    fs.accessSync(file, fs.constants.X_OK)
    return true
  } catch {
    return false
  }
}

function homeDir(): string {
  return process.env.HOME || os.homedir()
}

/** Locations that hold the Proton builds shipped with Steam or GE-Proton. */
export function protonSearchDirs(): string[] {
  const home = homeDir()
  const dirs = [
    path.join(home, '.steam', 'root', 'steamapps', 'common'),
    path.join(home, '.steam', 'steam', 'steamapps', 'common'),
    path.join(home, '.local', 'share', 'Steam', 'steamapps', 'common'),
    path.join(home, '.var', 'app', 'com.valvesoftware.Steam', 'data', 'Steam', 'steamapps', 'common'),
    path.join(home, '.steam', 'root', 'compatdata'),
    '/usr/share/steam/steamapps/common',
    '/usr/local/share/steam/steamapps/common'
  ]
  const extra: string[] = []
  for (const entry of safeReadDir(home)) {
    if (/^GE-Proton/i.test(entry) || /^Proton[-_ ]/i.test(entry)) extra.push(path.join(home, entry))
  }
  return [...dirs, ...extra]
}

function safeReadDir(dir: string): string[] {
  try {
    return fs.readdirSync(dir)
  } catch {
    return []
  }
}

/** Extracts the version from a Proton directory name or its `version` file. */
function protonVersion(dir: string): string {
  try {
    const versionFile = path.join(dir, 'version')
    if (exists(versionFile)) {
      const content = fs.readFileSync(versionFile, 'utf8').trim()
      if (content) return content
    }
  } catch {
    /* ignore */
  }
  const match = /(\d+(?:\.\d+)*)/.exec(path.basename(dir))
  return match ? match[1] : 'unknown'
}

/** Sorts Proton builds so that the newest stable one wins. */
function protonRank(candidate: RuntimeCandidate): number {
  const dir = path.basename(candidate.baseDir)
  if (/experimental/i.test(dir)) return -1
  const version = protonVersion(candidate.baseDir)
  const parts = version.split('.').map((part) => Number.parseInt(part, 10) || 0)
  return parts[0] * 1000 + (parts[1] ?? 0)
}

export function detectProton(): RuntimeCandidate[] {
  const found: RuntimeCandidate[] = []
  for (const dir of protonSearchDirs()) {
    let entries: string[]
    try {
      entries = fs.readdirSync(dir)
    } catch {
      continue
    }
    for (const entry of entries) {
      if (!/^proton/i.test(entry) && !/^GE-Proton/i.test(entry)) continue
      const baseDir = path.join(dir, entry)
      const script = path.join(baseDir, 'proton')
      if (!isExecutable(script)) continue
      const version = protonVersion(baseDir)
      found.push({
        kind: 'proton',
        id: `proton:${baseDir}`,
        label: `${path.basename(baseDir)}${version !== 'unknown' ? ` ${version}` : ''}`,
        path: script,
        baseDir,
        version,
        usable: true,
        detail: baseDir
      })
    }
  }
  return found.sort((a, b) => protonRank(b) - protonRank(a))
}

export function detectWine(): RuntimeCandidate[] {
  const found: RuntimeCandidate[] = []
  const paths = ['/usr/bin/wine', '/usr/local/bin/wine', '/opt/wine-stable/bin/wine', '/opt/wine-staging/bin/wine']
  for (const candidate of paths) {
    if (isExecutable(candidate)) {
      found.push({
        kind: 'wine',
        id: `wine:${candidate}`,
        label: `Wine (${candidate})`,
        path: candidate,
        baseDir: path.dirname(candidate),
        version: 'unknown',
        usable: true,
        detail: candidate
      })
    }
  }
  return found
}

/** Returns every runtime that can be used to execute the loader. */
export function detectRuntimes(settings?: RuntimeConfig): RuntimeCandidate[] {
  const candidates = [...detectProton(), ...detectWine()]

  if (settings?.protonPath && isExecutable(settings.protonPath)) {
    const baseDir = path.dirname(settings.protonPath)
    candidates.unshift({
      kind: 'proton',
      id: `proton:${baseDir}`,
      label: `${path.basename(baseDir)} (custom)`,
      path: settings.protonPath,
      baseDir,
      version: protonVersion(baseDir),
      usable: true,
      detail: baseDir
    })
  }

  if (settings?.winePath && isExecutable(settings.winePath)) {
    candidates.push({
      kind: 'wine',
      id: `wine:${settings.winePath}`,
      label: `Wine (custom)`,
      path: settings.winePath,
      baseDir: path.dirname(settings.winePath),
      version: 'unknown',
      usable: true,
      detail: settings.winePath
    })
  }

  return candidates
}

/** Chooses the runtime that should be used for a launch. */
export function pickRuntime(
  candidates: RuntimeCandidate[],
  settings: RuntimeConfig
): RuntimeCandidate | null {
  if (settings.kind === 'custom' && settings.customCommand.trim()) {
    return {
      kind: 'custom',
      id: 'custom',
      label: 'Custom command',
      path: settings.customCommand,
      baseDir: '',
      version: 'custom',
      usable: true,
      detail: settings.customCommand
    }
  }

  if (settings.kind === 'proton') {
    const explicit = candidates.find(
      (candidate) => candidate.kind === 'proton' && candidate.path === settings.protonPath
    )
    return explicit ?? candidates.find((candidate) => candidate.kind === 'proton') ?? null
  }

  if (settings.kind === 'wine') {
    const explicit = candidates.find(
      (candidate) => candidate.kind === 'wine' && candidate.path === settings.winePath
    )
    return explicit ?? candidates.find((candidate) => candidate.kind === 'wine') ?? null
  }

  // auto: Proton first (best game compatibility), Wine as a fallback.
  return candidates.find((candidate) => candidate.kind === 'proton') ??
    candidates.find((candidate) => candidate.kind === 'wine') ??
    null
}

export interface LaunchPlan {
  command: string
  /** Verb that has to be passed before the executable (`runinprefix` for Proton). */
  prefixArgs: string[]
  /** Arguments of the executable itself. */
  args: string[]
  env: Record<string, string>
  /** Mapper that converts Linux paths for this runtime. */
  mapper: PathMapper
  /** Human readable representation for the log panel. */
  description: string
}

export interface LaunchPlanOptions {
  runtime: RuntimeCandidate
  settings: RuntimeConfig
  /** Windows executable to run (already converted). */
  windowsExe: string
  /** Additional arguments. */
  args: string[]
  /** Root of the Steam installation (for `STEAM_COMPAT_CLIENT_INSTALL_PATH`). */
  steamRoot?: string
  /** Proton `STEAM_COMPAT_DATA_PATH`. */
  compatDataPath?: string
}

export function defaultCompatDataPath(): string {
  return path.join(homeDir(), '.local', 'share', 'Steam', 'steamapps', 'compatdata', 'sse-linux')
}

export function defaultWinePrefix(): string {
  return process.env.WINEPREFIX || path.join(homeDir(), '.wine')
}

/** Builds the command line used to start a Windows executable. */
export function buildLaunchPlan(options: LaunchPlanOptions): LaunchPlan {
  const { runtime, settings, windowsExe, args } = options
  const env: Record<string, string> = { ...(settings.env ?? {}) }

  if (runtime.kind === 'custom') {
    const template = settings.customCommand.trim()
    const command = template.replace('{exe}', quoteArg(windowsExe)).replace('{args}', args.map(quoteArg).join(' '))
    const [bin, ...rest] = command.split(' ').filter(Boolean)
    return {
      command: bin,
      prefixArgs: [],
      args: rest,
      env,
      mapper: new PathMapper(null),
      description: command
    }
  }

  if (runtime.kind === 'proton') {
    const compatDataPath = options.compatDataPath || settings.compatDataPath || defaultCompatDataPath()
    env.STEAM_COMPAT_DATA_PATH = compatDataPath
    env.STEAM_COMPAT_CLIENT_INSTALL_PATH = options.steamRoot || findSteamRoot() || homeDir()
    env.WINEPREFIX = path.join(compatDataPath, 'pfx')
    // `runinprefix` starts the executable directly inside the Proton prefix
    // instead of going through the emulated Steam client.
    return {
      command: runtime.path,
      prefixArgs: ['runinprefix'],
      args: [windowsExe, ...args],
      env,
      mapper: new PathMapper(path.join(compatDataPath, 'pfx', 'drive_c')),
      description: `${runtime.label} · runinprefix ${windowsExe}`
    }
  }

  const prefix = settings.winePrefix || defaultWinePrefix()
  env.WINEPREFIX = prefix
  return {
    command: runtime.path,
    prefixArgs: [],
    args: [windowsExe, ...args],
    env,
    mapper: new PathMapper(path.join(prefix, 'drive_c')),
    description: `${runtime.label} · ${windowsExe}`
  }
}

function quoteArg(value: string): string {
  return /[\s"']/.test(value) ? `"${value.replace(/"/g, '\\"')}"` : value
}

/** Locates the Steam installation directory. */
export function findSteamRoot(): string | null {
  const candidates = [
    path.join(homeDir(), '.steam', 'root'),
    path.join(homeDir(), '.steam', 'steam'),
    path.join(homeDir(), '.local', 'share', 'Steam'),
    path.join(homeDir(), '.var', 'app', 'com.valvesoftware.Steam', 'data', 'Steam'),
    '/usr/share/steam',
    '/usr/local/share/steam'
  ]
  for (const candidate of candidates) {
    if (exists(path.join(candidate, 'steamapps'))) return candidate
    if (exists(path.join(candidate, 'userdata'))) return candidate
  }
  return null
}

/** Runs a command and resolves with its stdout (used for version probes). */
export function runCommand(
  command: string,
  args: string[],
  env?: Record<string, string>,
  timeout = 8000
): Promise<string> {
  return new Promise((resolve) => {
    execFile(command, args, { env: { ...process.env, ...env }, timeout }, (error, stdout) => {
      resolve(error ? '' : stdout)
    })
  })
}
