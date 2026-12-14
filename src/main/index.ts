import { app, BrowserWindow, shell } from 'electron'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { registerIpc } from './ipc'
import { AppStore } from './core/store'

const __dirname_ = path.dirname(fileURLToPath(import.meta.url))

/** Folder that contains the SmartSteamEmu binaries shipped with the AppImage. */
function bundledPayloadFolder(): string | undefined {
  const candidate = app.isPackaged
    ? path.join(process.resourcesPath, 'smartsteamemu')
    : path.join(__dirname_, '../../resources/smartsteamemu')
  return candidate
}

const store = new AppStore({ bundledFolder: bundledPayloadFolder() })

let mainWindow: BrowserWindow | null = null

function createWindow(): void {
  mainWindow = new BrowserWindow({
    width: 1280,
    height: 840,
    minWidth: 940,
    minHeight: 620,
    show: false,
    backgroundColor: '#12101a',
    titleBarStyle: 'hidden',
    titleBarOverlay:
      process.platform === 'darwin'
        ? { color: '#00000000', symbolColor: '#e6e1e5', height: 44 }
        : undefined,
    webPreferences: {
      preload: path.join(__dirname_, '../preload/index.js'),
      sandbox: false,
      contextIsolation: true,
      nodeIntegration: false,
      spellcheck: false
    }
  })

  mainWindow.once('ready-to-show', () => {
    mainWindow?.show()
  })

  mainWindow.on('closed', () => {
    mainWindow = null
  })

  mainWindow.webContents.setWindowOpenHandler(({ url }) => {
    void shell.openExternal(url)
    return { action: 'deny' }
  })

  const devServerUrl = process.env.ELECTRON_RENDERER_URL
  if (devServerUrl) {
    void mainWindow.loadURL(devServerUrl)
  } else {
    void mainWindow.loadFile(path.join(__dirname_, '../renderer/index.html'))
  }
}

app.whenReady().then(async () => {
  await store.init()
  registerIpc(store, () => mainWindow)

  // Forward the launcher output and state changes to the renderer.
  store.onLog((message) => {
    mainWindow?.webContents.send('log:line', message)
  })
  store.onChange(() => {
    mainWindow?.webContents.send('state:changed', store.getState())
  })

  createWindow()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow()
  })
})

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit()
})

app.on('before-quit', () => {
  store.stopAll()
})

// The Windows launcher uses a single instance mutex; mirror that behaviour.
const gotLock = app.requestSingleInstanceLock()
if (!gotLock) {
  app.quit()
} else {
  app.on('second-instance', () => {
    if (mainWindow) {
      if (mainWindow.isMinimized()) mainWindow.restore()
      mainWindow.focus()
    }
  })
}

export { store }
