import { contextBridge, ipcRenderer } from 'electron'
import type {
  AppSettings,
  AppState,
  GameEntry,
  GlobalConfig,
  LaunchOptions,
  LaunchResult,
  SteamApiStatus,
  SteamLibrary
} from '@shared/types'
import type { SseApi } from '@shared/api'

/**
 * The only bridge between the renderer and the main process.
 * Everything is explicitly whitelisted – the renderer never touches Node.
 */
const api = {
  getState: (): Promise<AppState> => ipcRenderer.invoke('state:get'),
  saveConfig: (config: GlobalConfig): Promise<AppState> => ipcRenderer.invoke('config:save', config),
  saveSettings: (settings: AppSettings): Promise<AppState> =>
    ipcRenderer.invoke('settings:save', settings),
  upsertGame: (game: GameEntry): Promise<AppState> => ipcRenderer.invoke('game:upsert', game),
  removeGame: (game: GameEntry): Promise<AppState> => ipcRenderer.invoke('game:remove', game),
  launch: (game: GameEntry, options?: LaunchOptions): Promise<LaunchResult> =>
    ipcRenderer.invoke('game:launch', game, options ?? {}),
  previewIni: (game: GameEntry): Promise<string> => ipcRenderer.invoke('game:previewIni', game),
  scanSteam: (): Promise<SteamLibrary | null> => ipcRenderer.invoke('steam:scan'),
  steamLibraries: (): Promise<string[]> => ipcRenderer.invoke('steam:libraries'),
  refreshRuntimes: (): Promise<AppState> => ipcRenderer.invoke('runtime:refresh'),
  pickDirectory: (title?: string): Promise<string> => ipcRenderer.invoke('dialog:directory', title),
  pickFile: (title?: string, extensions?: string[]): Promise<string> =>
    ipcRenderer.invoke('dialog:file', title, extensions ?? []),
  verifySteamApi: (filePath: string): Promise<SteamApiStatus> =>
    ipcRenderer.invoke('file:verifySteamApi', filePath),
  readText: (filePath: string): Promise<string> => ipcRenderer.invoke('file:readText', filePath),
  dataUrl: (filePath: string): Promise<string> => ipcRenderer.invoke('file:dataUrl', filePath),
  readClipboard: (): Promise<string> => ipcRenderer.invoke('clipboard:readText'),
  openPath: (target: string): Promise<void> => ipcRenderer.invoke('shell:open', target),
  showItem: (target: string): Promise<void> => ipcRenderer.invoke('shell:showItem', target),
  openExternal: (url: string): Promise<void> => ipcRenderer.invoke('shell:openExternal', url),
  onLog: (listener: (message: string) => void): (() => void) => {
    const handler = (_event: unknown, message: string): void => listener(message)
    ipcRenderer.on('log:line', handler)
    return () => ipcRenderer.removeListener('log:line', handler)
  },
  onChange: (listener: (state: AppState) => void): (() => void) => {
    const handler = (_event: unknown, state: AppState): void => listener(state)
    ipcRenderer.on('state:changed', handler)
    return () => ipcRenderer.removeListener('state:changed', handler)
  },
  window: {
    minimize: (): Promise<void> => ipcRenderer.invoke('window:minimize'),
    toggleMaximize: (): Promise<boolean> => ipcRenderer.invoke('window:toggleMaximize'),
    close: (): Promise<void> => ipcRenderer.invoke('window:close'),
    isMaximized: (): Promise<boolean> => ipcRenderer.invoke('window:isMaximized')
  }
}

const exposed: SseApi = api

contextBridge.exposeInMainWorld('sse', exposed)
