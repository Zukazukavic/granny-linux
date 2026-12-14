import { create } from 'zustand'
import type {
  AppSettings,
  AppState,
  GameEntry,
  GlobalConfig,
  LaunchOptions,
  SteamLibrary
} from '@shared/types'

export interface Notice {
  message: string
  error?: boolean
}

interface UiState {
  state: AppState | null
  steam: SteamLibrary | null
  loading: boolean
  notice: Notice | null
  logLines: string[]
  logOpen: boolean
  search: string
  editorGame: GameEntry | null
  editorOpen: boolean
  globalSettingsOpen: boolean
  runtimeOpen: boolean

  init: () => Promise<void>
  applyState: (state: AppState) => void
  refresh: () => Promise<void>
  setState: (state: AppState) => void
  saveConfig: (config: GlobalConfig) => Promise<void>
  saveSettings: (settings: AppSettings) => Promise<void>
  upsertGame: (game: GameEntry) => Promise<void>
  removeGame: (game: GameEntry) => Promise<void>
  launch: (game: GameEntry, options?: LaunchOptions) => Promise<void>
  openEditor: (game: GameEntry | null) => void
  closeEditor: () => void
  setGlobalSettings: (open: boolean) => void
  setRuntimeOpen: (open: boolean) => void
  setSearch: (value: string) => void
  setLogOpen: (open: boolean) => void
  notify: (message: string, error?: boolean) => void
  dismiss: () => void
  appendLog: (line: string) => void
  clearLog: () => void
}

const MAX_LOG_LINES = 500

export const useUiStore = create<UiState>((set, get) => ({
  state: null,
  steam: null,
  loading: true,
  notice: null,
  logLines: [],
  logOpen: false,
  search: '',
  editorGame: null,
  editorOpen: false,
  globalSettingsOpen: false,
  runtimeOpen: false,

  init: async () => {
    const state = await window.sse.getState()
    set({ state, loading: false })
    applyTheme(state.settings)
  },

  /** Applies a state that was pushed by the main process. */
  applyState: (state: AppState) => {
    set({ state })
    applyTheme(state.settings)
  },

  refresh: async () => {
    const state = await window.sse.refreshRuntimes()
    set({ state })
    applyTheme(state.settings)
  },

  setState: (state) => set({ state }),

  saveConfig: async (config) => {
    const state = await window.sse.saveConfig(config)
    set({ state })
  },

  saveSettings: async (settings) => {
    const state = await window.sse.saveSettings(settings)
    set({ state })
    applyTheme(state.settings)
  },

  upsertGame: async (game) => {
    const state = await window.sse.upsertGame(game)
    set({ state })
  },

  removeGame: async (game) => {
    const state = await window.sse.removeGame(game)
    set({ state })
  },

  launch: async (game, options) => {
    const result = await window.sse.launch(game, options)
    if (result.ok) {
      set({ logOpen: true })
      get().notify(result.message)
    } else {
      get().notify(result.message, true)
    }
  },

  openEditor: (game) => set({ editorGame: game, editorOpen: true }),
  closeEditor: () => set({ editorOpen: false }),
  setGlobalSettings: (open) => set({ globalSettingsOpen: open }),
  setRuntimeOpen: (open) => set({ runtimeOpen: open }),
  setSearch: (value) => set({ search: value }),
  setLogOpen: (open) => set({ logOpen: open }),
  notify: (message, error) => set({ notice: { message, error } }),
  dismiss: () => set({ notice: null }),

  appendLog: (line) =>
    set((state) => {
      const lines = [...state.logLines, line]
      return { logLines: lines.length > MAX_LOG_LINES ? lines.slice(-MAX_LOG_LINES) : lines }
    }),

  clearLog: () => set({ logLines: [] })
}))

/** Applies the theme preferences to the document root. */
export function applyTheme(settings: AppSettings): void {
  const root = document.documentElement
  const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
  const theme = settings.theme === 'system' ? (prefersDark ? 'dark' : 'light') : settings.theme
  root.dataset.theme = theme
  root.dataset.seed = String(settings.seedColor % 7)
  root.dataset.motion = settings.reducedMotion ? 'reduced' : 'full'
  root.dataset.spatial = settings.spatial ? 'on' : 'off'
}
