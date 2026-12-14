import { BrowserWindow, clipboard, dialog, ipcMain, shell } from 'electron'
import fs from 'node:fs'
import path from 'node:path'
import type {
  AppSettings,
  GameEntry,
  GlobalConfig,
  LaunchOptions,
  SteamApiStatus,
  SteamLibrary
} from '@shared/types'
import type { AppStore } from './core/store'
import { scanSteam } from './core/steam'
import { verifySteamApi } from './core/authenticode'
import { readLibraryFolders } from './core/steam'

/** Bridges the renderer with the main process. */
export function registerIpc(store: AppStore, getWindow: () => BrowserWindow | null): void {
  ipcMain.handle('state:get', () => store.getState())

  ipcMain.handle('config:save', (_event, config: GlobalConfig) => {
    store.saveConfig(config)
    return store.getState()
  })

  ipcMain.handle('settings:save', (_event, settings: AppSettings) => {
    store.saveSettings(settings)
    return store.getState()
  })

  ipcMain.handle('game:upsert', (_event, game: GameEntry) => {
    store.upsertGame(game)
    return store.getState()
  })

  ipcMain.handle('game:remove', (_event, game: GameEntry) => {
    store.removeGame(game)
    return store.getState()
  })

  ipcMain.handle('game:launch', (_event, game: GameEntry, options: LaunchOptions) =>
    store.launch(game, options)
  )

  ipcMain.handle('game:previewIni', (_event, game: GameEntry) => store.previewIni(game))

  ipcMain.handle('steam:scan', (): SteamLibrary | null => scanSteam())

  ipcMain.handle('steam:libraries', (): string[] => {
    const root = scanSteam()?.steamRoot
    return root ? readLibraryFolders(root) : []
  })

  ipcMain.handle('runtime:refresh', () => {
    store.refresh()
    return store.getState()
  })

  ipcMain.handle('dialog:directory', async (_event, title: string): Promise<string> => {
    const options: Electron.OpenDialogOptions = {
      title: title || 'Select a folder',
      properties: ['openDirectory', 'createDirectory']
    }
    const window = getWindow()
    const result = window
      ? await dialog.showOpenDialog(window, options)
      : await dialog.showOpenDialog(options)
    return result.canceled ? '' : (result.filePaths[0] ?? '')
  })

  ipcMain.handle('dialog:file', async (_event, title: string, extensions: string[]): Promise<string> => {
    const options: Electron.OpenDialogOptions = {
      title: title || 'Select a file',
      properties: ['openFile'],
      filters:
        extensions.length > 0
          ? [{ name: extensions.join(', ').toUpperCase(), extensions }]
          : undefined
    }
    const window = getWindow()
    const result = window
      ? await dialog.showOpenDialog(window, options)
      : await dialog.showOpenDialog(options)
    return result.canceled ? '' : (result.filePaths[0] ?? '')
  })

  ipcMain.handle('file:verifySteamApi', (_event, filePath: string): SteamApiStatus =>
    verifySteamApi(filePath)
  )

  ipcMain.handle('file:readText', (_event, filePath: string): string => {
    try {
      return fs.readFileSync(filePath, 'utf8')
    } catch {
      return ''
    }
  })

  ipcMain.handle('file:dataUrl', (_event, filePath: string): string => {
    if (!filePath) return ''
    const extension = path.extname(filePath).toLowerCase()
    const mimeTypes: Record<string, string> = {
      '.png': 'image/png',
      '.jpg': 'image/jpeg',
      '.jpeg': 'image/jpeg',
      '.webp': 'image/webp',
      '.gif': 'image/gif',
      '.bmp': 'image/bmp',
      '.ico': 'image/x-icon',
      '.svg': 'image/svg+xml'
    }
    const mime = mimeTypes[extension]
    if (!mime) return ''
    try {
      const buffer = fs.readFileSync(filePath)
      return `data:${mime};base64,${buffer.toString('base64')}`
    } catch {
      return ''
    }
  })

  ipcMain.handle('clipboard:readText', () => clipboard.readText())

  ipcMain.handle('shell:open', (_event, target: string) => {
    if (!target) return
    void shell.openPath(target)
  })

  ipcMain.handle('shell:showItem', (_event, target: string) => {
    if (!target) return
    shell.showItemInFolder(target)
  })

  ipcMain.handle('shell:openExternal', (_event, url: string) => {
    if (!url) return
    void shell.openExternal(url)
  })

  ipcMain.handle('window:minimize', () => getWindow()?.minimize())

  ipcMain.handle('window:toggleMaximize', () => {
    const window = getWindow()
    if (!window) return false
    if (window.isMaximized()) window.unmaximize()
    else window.maximize()
    return window.isMaximized()
  })

  ipcMain.handle('window:close', () => getWindow()?.close())

  ipcMain.handle('window:isMaximized', () => getWindow()?.isMaximized() ?? false)

  ipcMain.handle('path:dirname', (_event, target: string) =>
    target ? path.dirname(target) : ''
  )
}
