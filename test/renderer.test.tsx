// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act } from 'react'
import { cleanup, render, screen } from '@testing-library/react'
import { App } from '../src/renderer/src/App'
import { defaultAppSettings } from '../src/main/core/defaults'
import { defaultGlobalConfig } from '../src/main/core/defaults'
import type { AppState } from '../src/shared/types'

const state: AppState = {
  config: {
    ...defaultGlobalConfig(),
    m_Apps: [
      {
        ...defaultGlobalConfig().m_Apps[0],
        GameName: 'Portal 2',
        AppId: 620,
        Path: '/games/portal2/portal2.exe'
      } as never
    ]
  },
  settings: defaultAppSettings(),
  payload: {
    source: 'bundled',
    folder: '/home/user/.local/share/sse-linux/SmartSteamEmu',
    loader32: 'SmartSteamLoader.exe',
    loader64: 'SmartSteamLoader_x64.exe',
    dll32: 'SmartSteamEmu.dll',
    dll64: 'SmartSteamEmu64.dll',
    overlayLanguage: 'Language.ini',
    complete: true
  },
  runtimes: [
    { kind: 'proton', label: 'Proton 9.0', path: '/proton', version: '9.0', usable: true }
  ],
  steam: {
    steamRoot: '/home/user/.local/share/Steam',
    libraries: ['/home/user/.local/share/Steam'],
    games: []
  },
  configPath: '/home/user/.config/sse-linux/config.xml',
  sseFolder: '/home/user/.local/share/sse-linux/SmartSteamEmu',
  logLines: []
}

beforeEach(() => {
  ;(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true

  Object.defineProperty(window, 'matchMedia', {
    writable: true,
    value: (query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
      addListener: () => undefined,
      removeListener: () => undefined,
      dispatchEvent: () => false
    })
  })

  Object.defineProperty(window, 'sse', {
    writable: true,
    value: {
      getState: vi.fn(async () => state),
      saveConfig: vi.fn(async () => state),
      saveSettings: vi.fn(async () => state),
      upsertGame: vi.fn(async () => state),
      removeGame: vi.fn(async () => state),
      launch: vi.fn(async () => ({ ok: true, message: 'Game started' })),
      previewIni: vi.fn(async () => '[Launcher]\r\n'),
      scanSteam: vi.fn(async () => state.steam),
      steamLibraries: vi.fn(async () => []),
      refreshRuntimes: vi.fn(async () => state),
      pickDirectory: vi.fn(async () => ''),
      pickFile: vi.fn(async () => ''),
      verifySteamApi: vi.fn(async () => ({
        path: '',
        exists: false,
        signed: false,
        signers: [],
        sha256: '',
        size: 0
      })),
      readText: vi.fn(async () => ''),
      dataUrl: vi.fn(async () => ''),
      readClipboard: vi.fn(async () => ''),
      openPath: vi.fn(async () => undefined),
      showItem: vi.fn(async () => undefined),
      openExternal: vi.fn(async () => undefined),
      onLog: vi.fn(() => () => undefined),
      onChange: vi.fn(() => () => undefined),
      window: {
        minimize: vi.fn(async () => undefined),
        toggleMaximize: vi.fn(async () => false),
        close: vi.fn(async () => undefined),
        isMaximized: vi.fn(async () => false)
      }
    }
  })
})

afterEach(() => {
  cleanup()
})

describe('renderer', () => {
  it('renders the library with the configured games', async () => {
    await act(async () => {
      render(<App />)
    })

    expect(screen.getByText('Library')).toBeTruthy()
    expect(screen.getByText('Portal 2')).toBeTruthy()
    expect(screen.getByText('AppID 620')).toBeTruthy()
  })

  it('switches to the runtime page', async () => {
    await act(async () => {
      render(<App />)
    })

    const runtimeButton = screen.getByTitle('Runtime')
    await act(async () => {
      runtimeButton.click()
    })

    expect(screen.getByText('Windows runtime')).toBeTruthy()
    expect(screen.getByText('Proton 9.0')).toBeTruthy()
  })

  it('opens the global settings and switches between the tabs', async () => {
    await act(async () => {
      render(<App />)
    })

    const settingsButton = screen.getByTitle('Global settings')
    await act(async () => {
      settingsButton.click()
    })

    expect(screen.getByText('Basic')).toBeTruthy()
    expect(screen.getByText('Advanced')).toBeTruthy()

    const networking = screen.getByText('Networking')
    await act(async () => {
      networking.click()
    })

    expect(screen.getByText('Port')).toBeTruthy()
    expect(screen.getByText('Maximum port')).toBeTruthy()
  })

  it('shows the about page with the runtime details', async () => {
    await act(async () => {
      render(<App />)
    })

    const aboutButton = screen.getByTitle('About')
    await act(async () => {
      aboutButton.click()
    })

    expect(screen.getByText('SmartSteamEmu Linux')).toBeTruthy()
    expect(screen.getByText('Proton 9.0')).toBeTruthy()
  })

  it('starts a game through the main process', async () => {
    await act(async () => {
      render(<App />)
    })

    const launchButton = screen.getByText('Launch')
    await act(async () => {
      launchButton.click()
    })

    expect(window.sse.launch).toHaveBeenCalled()
    const call = (window.sse.launch as ReturnType<typeof vi.fn>).mock.calls[0]
    expect(call[0].GameName).toBe('Portal 2')
  })

  it('opens the game editor', async () => {
    await act(async () => {
      render(<App />)
    })

    const editButton = screen.getByText('Edit')
    await act(async () => {
      editButton.click()
    })

    expect(screen.getByText('Game settings — Portal 2')).toBeTruthy()
    expect(screen.getByLabelText('Game name')).toBeTruthy()
  })
})
