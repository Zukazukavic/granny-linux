import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { AppStore } from '../src/main/core/store'
import { defaultGameEntry } from '../src/main/core/defaults'

let workspace = ''

function createWorkspace(): void {
  workspace = fs.mkdtempSync(path.join(os.tmpdir(), 'sse-launch-'))
}

beforeEach(() => {
  createWorkspace()
})

afterEach(() => {
  fs.rmSync(workspace, { recursive: true, force: true })
})

/** Creates a fake SmartSteamEmu installation and a fake `proton` script. */
function createFakeEnvironment(): {
  sseFolder: string
  protonPath: string
  argsFile: string
} {
  const sseFolder = path.join(workspace, 'SmartSteamEmu')
  fs.mkdirSync(sseFolder, { recursive: true })
  fs.writeFileSync(path.join(sseFolder, 'SmartSteamLoader.exe'), 'MZ')
  fs.writeFileSync(path.join(sseFolder, 'SmartSteamLoader_x64.exe'), 'MZ')
  fs.writeFileSync(path.join(sseFolder, 'SmartSteamEmu.dll'), 'MZ')
  fs.writeFileSync(path.join(sseFolder, 'SmartSteamEmu64.dll'), 'MZ')

  const argsFile = path.join(workspace, 'proton-args.txt')
  const protonPath = path.join(workspace, 'proton')
  fs.writeFileSync(
    protonPath,
    `#!/bin/sh\nprintf '%s\\n' "$@" > "${argsFile}"\nexit 0\n`,
    { mode: 0o755 }
  )

  return { sseFolder, protonPath, argsFile }
}

describe('launch pipeline', () => {
  it('writes launcher.ini and starts the loader through proton', async () => {
    const { sseFolder, protonPath, argsFile } = createFakeEnvironment()

    const store = new AppStore({
      configDir: path.join(workspace, 'config'),
      dataDir: path.join(workspace, 'data')
    })
    await store.init()

    store.saveSettings({
      ...store.getSettings(),
      sseFolder,
      runtime: {
        ...store.getSettings().runtime,
        kind: 'proton',
        protonPath,
        compatDataPath: path.join(workspace, 'compatdata')
      }
    })

    const game = {
      ...defaultGameEntry(),
      GameName: 'Portal 2',
      AppId: 620,
      Path: path.join(workspace, 'games', 'portal2.exe'),
      StartIn: path.join(workspace, 'games'),
      Use64Launcher: true
    }

    const result = await store.launch(game)
    expect(result.ok).toBe(true)

    // The ini is written next to the emulator and encoded like the Windows one.
    const iniPath = path.join(sseFolder, 'launcher.ini')
    expect(fs.existsSync(iniPath)).toBe(true)
    const ini = fs.readFileSync(iniPath)
    expect(ini.subarray(0, 2).toString('hex')).toBe('fffe')
    const text = ini.subarray(2).toString('utf16le')
    expect(text).toContain('[Launcher]')
    expect(text).toContain('AppId = 620')
    expect(text).toContain('SmartSteamEmu.dll')

    // The loader is started through proton with the ini as argument.
    await new Promise((resolve) => setTimeout(resolve, 400))
    const args = fs.readFileSync(argsFile, 'utf8').split('\n').filter(Boolean)
    expect(args[0]).toBe('runinprefix')
    expect(args[1]).toMatch(/SmartSteamLoader_x64\.exe$/)
    expect(args[1].startsWith('Z:\\')).toBe(true)
    expect(args[2]).toMatch(/launcher\.ini$/)
    expect(args[2].startsWith('Z:\\')).toBe(true)
  })

  it('refuses to launch when the emulator binaries are missing', async () => {
    const store = new AppStore({
      configDir: path.join(workspace, 'config'),
      dataDir: path.join(workspace, 'data')
    })
    await store.init()

    const result = await store.launch({ ...defaultGameEntry(), GameName: 'Nothing' })
    expect(result.ok).toBe(false)
    expect(result.message).toContain('SmartSteamEmu binaries were not found')
  })

  it('previews the ini without starting anything', async () => {
    const { sseFolder } = createFakeEnvironment()

    const store = new AppStore({
      configDir: path.join(workspace, 'config'),
      dataDir: path.join(workspace, 'data')
    })
    await store.init()
    store.saveSettings({ ...store.getSettings(), sseFolder })

    const ini = store.previewIni({
      ...defaultGameEntry(),
      GameName: 'Portal 2',
      AppId: 620,
      Path: '/games/portal2.exe'
    })

    expect(ini).toContain('[SSEOverlay]')
    expect(ini).toContain('DisableOverlay = False')
    expect(ini).toContain('OnlineMode = True')
  })
})
