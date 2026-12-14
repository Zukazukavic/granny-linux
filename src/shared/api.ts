import type {
  AppSettings,
  AppState,
  GameEntry,
  GlobalConfig,
  LaunchOptions,
  LaunchResult,
  SteamApiStatus,
  SteamLibrary
} from './types'

/**
 * The API that the preload script exposes to the renderer.
 *
 * It is declared separately from the preload implementation so that the
 * renderer can be type checked without pulling in the Electron typings.
 */
export interface SseApi {
  getState(): Promise<AppState>
  saveConfig(config: GlobalConfig): Promise<AppState>
  saveSettings(settings: AppSettings): Promise<AppState>
  upsertGame(game: GameEntry): Promise<AppState>
  removeGame(game: GameEntry): Promise<AppState>
  launch(game: GameEntry, options?: LaunchOptions): Promise<LaunchResult>
  previewIni(game: GameEntry): Promise<string>
  scanSteam(): Promise<SteamLibrary | null>
  steamLibraries(): Promise<string[]>
  refreshRuntimes(): Promise<AppState>
  pickDirectory(title?: string): Promise<string>
  pickFile(title?: string, extensions?: string[]): Promise<string>
  verifySteamApi(filePath: string): Promise<SteamApiStatus>
  readText(filePath: string): Promise<string>
  dataUrl(filePath: string): Promise<string>
  readClipboard(): Promise<string>
  openPath(target: string): Promise<void>
  showItem(target: string): Promise<void>
  openExternal(url: string): Promise<void>
  onLog(listener: (message: string) => void): () => void
  onChange(listener: (state: AppState) => void): () => void
  window: {
    minimize(): Promise<void>
    toggleMaximize(): Promise<boolean>
    close(): Promise<void>
    isMaximized(): Promise<boolean>
  }
}
