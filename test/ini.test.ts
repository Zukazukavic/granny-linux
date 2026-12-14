import { describe, expect, it } from 'vitest'
import { buildLauncherIni, encodeUtf16 } from '../src/main/core/ini'
import { defaultGameEntry, defaultGlobalConfig } from '../src/main/core/defaults'
import { linuxToWindowsPath, PathMapper, windowsToLinuxPath } from '../src/main/core/winpath'
import type { GameEntry, GlobalConfig } from '../src/shared/types'

const SSE_FOLDER = '/home/user/.local/share/sse-linux/SmartSteamEmu'
const GAME = '/home/user/games/Portal 2/portal2.exe'

function mapper(): PathMapper {
  return new PathMapper(null)
}

function makeGame(overrides: Partial<GameEntry> = {}): GameEntry {
  return { ...defaultGameEntry(), ...overrides }
}

function makeConfig(overrides: Partial<GlobalConfig> = {}): GlobalConfig {
  return { ...defaultGlobalConfig(), ...overrides }
}

describe('launcher.ini', () => {
  it('produces the same sections as the Windows launcher', () => {
    const ini = buildLauncherIni({
      game: makeGame({ GameName: 'Portal 2', AppId: 620, Path: GAME, StartIn: '/home/user/games/Portal 2' }),
      config: makeConfig(),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    const sections = ini
      .split('\r\n')
      .filter((line) => line.startsWith('['))
      .map((line) => line.trim())

    expect(sections).toEqual([
      '[Launcher]',
      '[SmartSteamEmu]',
      '[Achievements]',
      '[SSEOverlay]',
      '[DirectPatch]',
      '[Debug]',
      '[DLC]',
      '[Networking]',
      '[PlayerManagement]'
    ])
  })

  it('writes the loader keys exactly like the C# implementation', () => {
    const ini = buildLauncherIni({
      game: makeGame({
        GameName: 'Portal 2',
        AppId: 620,
        Path: GAME,
        StartIn: '/home/user/games/Portal 2',
        CommandLine: '-steam',
        Persist: true,
        InjectDll: true,
        Use64Launcher: true
      }),
      config: makeConfig({ ParanoidMode: true }),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    expect(ini).toContain(`Target = Z:\\home\\user\\games\\Portal 2\\portal2.exe\r\n`)
    expect(ini).toContain(`StartIn = Z:\\home\\user\\games\\Portal 2\r\n`)
    expect(ini).toContain('CommandLine = -steam\r\n')
    expect(ini).toContain(`SteamClientPath = Z:\\home\\user\\.local\\share\\sse-linux\\SmartSteamEmu\\SmartSteamEmu.dll\r\n`)
    expect(ini).toContain(`SteamClientPath64 = Z:\\home\\user\\.local\\share\\sse-linux\\SmartSteamEmu\\SmartSteamEmu64.dll\r\n`)
    expect(ini).toContain('Persist = 1\r\n')
    expect(ini).toContain('ParanoidMode = 1\r\n')
    expect(ini).toContain('InjectDll = 1\r\n')
  })

  it('uses the C# boolean spelling for the emulator section', () => {
    const ini = buildLauncherIni({
      game: makeGame({ AppId: 620, Path: GAME }),
      config: makeConfig(),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    expect(ini).toContain('LowViolence = False\r\n')
    expect(ini).toContain('StorageOnAppdata = True\r\n')
    expect(ini).toContain('SeparateStorageByName = False\r\n')
    expect(ini).toContain('EnableLobbyFilter = True\r\n')
    expect(ini).toContain('SecuredServer = True\r\n')
  })

  it('inherits the global setting when the per game value is -1', () => {
    const ini = buildLauncherIni({
      game: makeGame({ AppId: 620, Path: GAME, LowViolence: -1, EnableHTTP: 1 }),
      config: makeConfig({ LowViolence: true, EnableHTTP: false }),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    expect(ini).toContain('LowViolence = True\r\n')
    expect(ini).toContain('EnableHTTP = True\r\n')
  })

  it('writes the DLC section and skips disabled entries', () => {
    const ini = buildLauncherIni({
      game: makeGame({
        AppId: 620,
        Path: GAME,
        DefaultDlcSubscribed: false,
        DlcList: [
          { DlcId: 'src1', DlcName: 'First', Disabled: false },
          { DlcId: 'src2', DlcName: 'Second', Disabled: true }
        ]
      }),
      config: makeConfig(),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    expect(ini).toContain('[DLC]\r\nDefault = False\r\nsrc1 = First\r\n')
    expect(ini).not.toContain('src2 = Second')
  })

  it('writes the networking and player management sections', () => {
    const ini = buildLauncherIni({
      game: makeGame({ AppId: 620, Path: GAME }),
      config: makeConfig({
        MasterServerAddress: ['188.40.40.201:27010'],
        BroadcastAddress: ['255.255.255.255'],
        BanList: ['76561198000000000'],
        AdminPass: 'secret',
        AllowAnyoneConnect: false
      }),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    expect(ini).toContain('MasterServer = 188.40.40.201:27010 \r\n')
    expect(ini).toContain('MasterServerGoldSrc = 188.40.40.201:27010 \r\n')
    expect(ini).toContain('BroadcastAddress = 255.255.255.255 \r\n')
    expect(ini).toContain('ListenPort = 31313\r\n')
    expect(ini).toContain('MaximumPort = 10\r\n')
    expect(ini).toContain('DiscoveryInterval = 3\r\n')
    expect(ini).toContain('MaximumConnection = 200\r\n')
    expect(ini).toContain('AllowAnyoneConnect = False\r\n')
    expect(ini).toContain('AdminPassword = secret\r\n')
    expect(ini).toContain('76561198000000000 = 0\r\n')
  })

  it('adds the remote storage path only when it is set', () => {
    const without = buildLauncherIni({
      game: makeGame({ AppId: 620, Path: GAME }),
      config: makeConfig(),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })
    expect(without).not.toContain('RemoteStoragePath')

    const withPath = buildLauncherIni({
      game: makeGame({ AppId: 620, Path: GAME, RemoteStoragePath: '/home/user/saves' }),
      config: makeConfig(),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })
    expect(withPath).toContain('RemoteStoragePath = Z:\\home\\user\\saves\r\n')
  })

  it('appends the extra settings verbatim', () => {
    const ini = buildLauncherIni({
      game: makeGame({ AppId: 620, Path: GAME, Extras: 'RandomItemAwards = 1' }),
      config: makeConfig(),
      sseFolder: SSE_FOLDER,
      toWindowsPath: mapper().toWindows.bind(mapper())
    })

    expect(ini).toContain('RandomItemAwards = 1\r\n')
  })

  it('encodes the file as UTF-16LE with a byte order mark', () => {
    const buffer = encodeUtf16('hello')
    expect(buffer.subarray(0, 2).toString('hex')).toBe('fffe')
    expect(buffer.subarray(2).toString('utf16le')).toBe('hello')
  })
})

describe('path translation', () => {
  it('maps absolute Linux paths to the Z: drive', () => {
    expect(linuxToWindowsPath('/home/user/game.exe')).toBe('Z:\\home\\user\\game.exe')
  })

  it('keeps Windows paths untouched', () => {
    expect(linuxToWindowsPath('C:\\Games\\game.exe')).toBe('C:\\Games\\game.exe')
  })

  it('maps Windows paths back to Linux', () => {
    expect(windowsToLinuxPath('Z:\\home\\user\\game.exe')).toBe('/home/user/game.exe')
  })

  it('uses C: for files inside a Proton prefix', () => {
    const pathMapper = new PathMapper('/home/user/compatdata/123/pfx/drive_c')
    expect(pathMapper.toWindows('/home/user/compatdata/123/pfx/drive_c/Games/game.exe')).toBe(
      'C:\\Games\\game.exe'
    )
    expect(pathMapper.toWindows('/home/user/other/game.exe')).toBe('Z:\\home\\user\\other\\game.exe')
    expect(pathMapper.toLinux('C:\\Games\\game.exe')).toBe(
      '/home/user/compatdata/123/pfx/drive_c/Games/game.exe'
    )
  })
})
