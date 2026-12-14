import { EventEmitter } from 'node:events'
import fs from 'node:fs'
import path from 'node:path'
import { spawn, type ChildProcess } from 'node:child_process'
import type {
  AppSettings,
  AppState,
  GameEntry,
  GlobalConfig,
  LaunchOptions,
  LaunchResult,
  PayloadStatus,
  SteamLibrary
} from '@shared/types'
import { defaultAppSettings, defaultGlobalConfig, normaliseGlobalConfig } from './defaults'
import { buildLauncherIni, encodeUtf16 } from './ini'
import { ensureDir, ensureWritableSseFolder, locatePayload, resolveAppPaths, type AppPaths } from './paths'
import { buildLaunchPlan, detectRuntimes, pickRuntime, type RuntimeCandidate } from './runtime'
import { scanSteam } from './steam'
import { parseConfig as parseConfigSafe, serialiseConfig as serialiseConfigSafe } from './xml'

/**
 * Application state.
 *
 * Owns the configuration (`config.xml`, shared with the Windows launcher), the
 * Linux specific settings, and the launch pipeline that turns a game entry
 * into a running SmartSteamEmu session.
 */
export class AppStore extends EventEmitter {
  readonly paths: AppPaths
  private config: GlobalConfig = defaultGlobalConfig()
  private settings: AppSettings = defaultAppSettings()
  private payload: PayloadStatus = {
    source: 'missing',
    folder: '',
    loader32: '',
    loader64: '',
    dll32: '',
    dll64: '',
    overlayLanguage: '',
    complete: false
  }
  private steam: SteamLibrary | null = null
  private runtimes: RuntimeCandidate[] = []
  private readonly bundledFolder?: string
  private running: ChildProcess[] = []

  constructor(options: { configDir?: string; dataDir?: string; bundledFolder?: string } = {}) {
    super()
    this.paths = resolveAppPaths(options)
    this.bundledFolder = options.bundledFolder
  }

  /* ------------------------------------------------------------- lifecycle */

  async init(): Promise<void> {
    ensureDir(this.paths.configDir)
    ensureDir(this.paths.dataDir)
    ensureDir(this.paths.logDir)

    this.settings = this.loadSettings()
    this.config = this.loadConfig()

    this.refreshPayload()
    this.refreshRuntimes()
    this.refreshSteam()
  }

  private loadSettings(): AppSettings {
    const defaults = defaultAppSettings()
    try {
      const raw = fs.readFileSync(this.paths.settingsPath, 'utf8')
      const parsed = JSON.parse(raw) as Partial<AppSettings>
      return {
        ...defaults,
        ...parsed,
        runtime: {
          ...defaults.runtime,
          ...(parsed.runtime ?? {}),
          env: { ...(parsed.runtime?.env ?? {}) }
        }
      }
    } catch {
      return defaults
    }
  }

  private loadConfig(): GlobalConfig {
    const configPath = this.settings.configPath || this.paths.configPath
    try {
      const raw = fs.readFileSync(configPath, 'utf8')
      return normaliseGlobalConfig(parseConfigSafe(raw))
    } catch {
      return defaultGlobalConfig()
    }
  }

  /** Reloads the payload/runtimes/Steam state (after the user changed a path). */
  refresh(): void {
    this.refreshPayload()
    this.refreshRuntimes()
    this.refreshSteam()
    this.emit('change')
  }

  private refreshPayload(): void {
    const userFolder = this.settings.sseFolder || undefined
    const lookup = locatePayload({
      userFolder,
      bundledFolder: this.bundledFolder
    })

    if (lookup.files && lookup.status.source === 'bundled') {
      // The bundle is read-only – copy it to a writable location.
      const result = ensureWritableSseFolder(this.paths, this.bundledFolder)
      this.payload = {
        ...lookup.status,
        folder: result.folder,
        loader32: path.join(result.folder, 'SmartSteamLoader.exe'),
        loader64: path.join(result.folder, 'SmartSteamLoader_x64.exe'),
        dll32: path.join(result.folder, 'SmartSteamEmu.dll'),
        dll64: path.join(result.folder, 'SmartSteamEmu64.dll'),
        overlayLanguage: path.join(
          result.folder,
          'SmartSteamEmu',
          'Plugins',
          'SSEOverlay',
          'Language.ini'
        ),
        complete: true
      }
      if (result.copied || this.settings.sseFolder !== result.folder) {
        this.settings.sseFolder = result.folder
        this.persistSettings()
      }
      return
    }

    this.payload = lookup.status
  }

  private refreshRuntimes(): void {
    this.runtimes = detectRuntimes(this.settings.runtime)
  }

  private refreshSteam(): void {
    this.steam = scanSteam()
  }

  /* --------------------------------------------------------------- getters */

  getState(): AppState {
    return {
      config: this.config,
      settings: this.settings,
      payload: this.payload,
      runtimes: this.runtimes.map((runtime) => ({
        kind: runtime.kind,
        label: runtime.label,
        path: runtime.path,
        version: runtime.version,
        usable: runtime.usable
      })),
      steam: this.steam,
      configPath: this.settings.configPath || this.paths.configPath,
      sseFolder: this.payload.folder,
      logLines: []
    }
  }

  getConfig(): GlobalConfig {
    return this.config
  }

  getSettings(): AppSettings {
    return this.settings
  }

  getPayload(): PayloadStatus {
    return this.payload
  }

  /* --------------------------------------------------------------- setters */

  saveConfig(config: GlobalConfig): void {
    this.config = normaliseGlobalConfig(config)
    this.persistConfig()
    this.emit('change')
  }

  saveSettings(settings: AppSettings): void {
    const previousFolder = this.settings.sseFolder
    const previousRuntime = JSON.stringify(this.settings.runtime)
    this.settings = {
      ...this.settings,
      ...settings,
      runtime: { ...this.settings.runtime, ...settings.runtime }
    }
    this.persistSettings()
    if (previousFolder !== this.settings.sseFolder) {
      this.refreshPayload()
    }
    // Scanning the file system for Proton and Wine is expensive – only do it
    // when the runtime configuration actually changed.
    if (previousRuntime !== JSON.stringify(this.settings.runtime)) {
      this.refreshRuntimes()
    }
    this.emit('change')
  }

  private persistConfig(): void {
    const target = this.settings.configPath || this.paths.configPath
    ensureDir(path.dirname(target))
    try {
      fs.writeFileSync(target, serialiseConfigSafe(this.config), 'utf8')
    } catch (error) {
      this.log(`Could not write ${target}: ${error instanceof Error ? error.message : error}`)
    }
  }

  private persistSettings(): void {
    ensureDir(this.paths.configDir)
    try {
      fs.writeFileSync(this.paths.settingsPath, `${JSON.stringify(this.settings, null, 2)}\n`, 'utf8')
    } catch (error) {
      this.log(`Could not write settings: ${error instanceof Error ? error.message : error}`)
    }
  }

  /* --------------------------------------------------------------- library */

  listGames(): GameEntry[] {
    return this.config.m_Apps ?? []
  }

  upsertGame(game: GameEntry): void {
    const apps = this.config.m_Apps ?? []
    const index = apps.findIndex((entry) => entry.GameName === game.GameName && entry.AppId === game.AppId)
    if (index >= 0) apps[index] = game
    else apps.push(game)
    this.config.m_Apps = apps
    this.persistConfig()
    this.emit('change')
  }

  removeGame(game: GameEntry): void {
    this.config.m_Apps = (this.config.m_Apps ?? []).filter(
      (entry) => !(entry.GameName === game.GameName && entry.AppId === game.AppId)
    )
    this.persistConfig()
    this.emit('change')
  }

  /* ---------------------------------------------------------------- launch */

  /** Builds the `launcher.ini` for a game without starting it. */
  previewIni(game: GameEntry, options: LaunchOptions = {}): string {
    const plan = this.currentPlan()
    return buildLauncherIni({
      game,
      config: this.config,
      sseFolder: this.payload.folder,
      toWindowsPath: plan.mapper.toWindows.bind(plan.mapper),
      extraArgs: options.extraArgs
    })
  }

  private currentPlan(): { mapper: { toWindows: (path: string) => string } } {
    const runtime = pickRuntime(this.runtimes, this.settings.runtime)
    const compatDataPath =
      this.settings.runtime.compatDataPath || path.join(this.paths.dataDir, 'compatdata')
    const steamRoot = this.steam?.steamRoot
    const plan = buildLaunchPlan({
      runtime: runtime ?? {
        kind: 'none',
        id: 'none',
        label: 'none',
        path: '',
        baseDir: '',
        version: '',
        usable: false,
        detail: ''
      },
      settings: this.settings.runtime,
      windowsExe: '',
      args: [],
      steamRoot,
      compatDataPath
    })
    return plan
  }

  /** Starts a game through the SmartSteamEmu loader. */
  async launch(game: GameEntry, options: LaunchOptions = {}): Promise<LaunchResult> {
    if (!this.payload.complete) {
      return {
        ok: false,
        message:
          'The SmartSteamEmu binaries were not found. Point the launcher to your SmartSteamEmu folder in the Runtime settings.'
      }
    }

    const runtime = pickRuntime(this.runtimes, this.settings.runtime)
    if (!runtime) {
      return {
        ok: false,
        message:
          'No Wine or Proton runtime was found. Install Proton (Steam → Settings → Compatibility) or plain Wine and try again.'
      }
    }

    const compatDataPath =
      this.settings.runtime.compatDataPath || path.join(this.paths.dataDir, 'compatdata')
    const steamRoot = this.steam?.steamRoot

    const plan = buildLaunchPlan({
      runtime,
      settings: this.settings.runtime,
      windowsExe: '',
      args: [],
      steamRoot,
      compatDataPath
    })

    const loaderPath = game.Use64Launcher ? this.payload.loader64 : this.payload.loader32
    const loaderWindows = plan.mapper.toWindows(loaderPath)

    if (options.withoutEmu) {
      const exeWindows = plan.mapper.toWindows(game.Path)
      return this.spawnProcess(
        plan.command,
        [...plan.prefixArgs, exeWindows, ...(options.extraArgs ? [options.extraArgs] : [])],
        plan.env,
        plan.description
      )
    }

    const iniText = buildLauncherIni({
      game,
      config: this.config,
      sseFolder: this.payload.folder,
      toWindowsPath: plan.mapper.toWindows.bind(plan.mapper),
      extraArgs: options.extraArgs
    })

    // Proton refuses to start when the compatibility data path is missing.
    if (runtime.kind === 'proton') {
      try {
        fs.mkdirSync(compatDataPath, { recursive: true })
      } catch (error) {
        return {
          ok: false,
          message: `Could not create the Proton prefix directory: ${
            error instanceof Error ? error.message : error
          }`
        }
      }
    }

    const iniPath = path.join(this.payload.folder, 'launcher.ini')
    try {
      fs.writeFileSync(iniPath, encodeUtf16(iniText))
    } catch (error) {
      return {
        ok: false,
        message: `Could not write launcher.ini: ${error instanceof Error ? error.message : error}`
      }
    }

    // The Windows launcher empties the log before a run when configured to do so.
    if (this.config.CleanLog && this.config.EnableLog) {
      const logFile = path.join(this.payload.folder, 'SmartSteamEmu.log')
      try {
        if (fs.existsSync(logFile)) fs.writeFileSync(logFile, '')
      } catch {
        /* not fatal */
      }
    }

    this.log(`launcher.ini written to ${iniPath}`)
    this.log(iniText.replace(/\r\n/g, '\n'))

    return this.spawnProcess(
      plan.command,
      [...plan.prefixArgs, loaderWindows, iniPathWindows(plan, iniPath)],
      plan.env,
      plan.description
    )
  }

  private spawnProcess(
    command: string,
    args: string[],
    env: Record<string, string>,
    description: string
  ): LaunchResult {
    try {
      const child = spawn(command, args, {
        env: { ...process.env, ...env },
        stdio: ['ignore', 'pipe', 'pipe']
      })

      this.running.push(child)
      this.log(`$ ${description}`)

      child.stdout?.on('data', (chunk: Buffer) => this.log(chunk.toString().trimEnd()))
      child.stderr?.on('data', (chunk: Buffer) => this.log(chunk.toString().trimEnd()))
      child.on('error', (error) => this.log(`Runtime error: ${error.message}`))
      child.on('exit', (code) => {
        this.running = this.running.filter((entry) => entry !== child)
        this.log(`Process exited with code ${code ?? 'null'}`)
      })

      return { ok: true, message: 'Game started', command: description, pid: child.pid }
    } catch (error) {
      return {
        ok: false,
        message: `Could not start the game: ${error instanceof Error ? error.message : error}`,
        command: description
      }
    }
  }

  /** Stops every running game. */
  stopAll(): void {
    for (const child of this.running) {
      try {
        child.kill()
      } catch {
        /* ignore */
      }
    }
    this.running = []
  }

  /* ------------------------------------------------------------------ logs */

  log(message: string): void {
    if (!message) return
    this.emit('log', message)
  }

  onLog(listener: (message: string) => void): void {
    this.on('log', listener)
  }

  onChange(listener: () => void): void {
    this.on('change', listener)
  }
}

function iniPathWindows(plan: { mapper: { toWindows: (path: string) => string } }, iniPath: string): string {
  return plan.mapper.toWindows(iniPath)
}
