import { useEffect, useState } from 'react'
import { useUiStore } from './state/store'
import { LibraryPage } from './pages/LibraryPage'
import { GameEditor } from './pages/GameEditor'
import { GlobalSettings } from './pages/GlobalSettings'
import { RuntimePage } from './pages/RuntimePage'
import { AboutPage } from './pages/AboutPage'
import { LogPanel } from './pages/LogPanel'
import { Button, Snackbar } from './components/ui'
import { CloseIcon, LayersIcon, LibraryIcon, SettingsIcon, TerminalIcon } from './components/Icons'

type NavId = 'library' | 'runtime' | 'about'

const NAV_ITEMS: Array<{ id: NavId; label: string; icon: JSX.Element }> = [
  { id: 'library', label: 'Library', icon: <LibraryIcon size={22} /> },
  { id: 'runtime', label: 'Runtime', icon: <LayersIcon size={22} /> },
  { id: 'about', label: 'About', icon: <SettingsIcon size={22} /> }
]

export function App(): JSX.Element {
  const init = useUiStore((value) => value.init)
  const state = useUiStore((value) => value.state)
  const loading = useUiStore((value) => value.loading)
  const notice = useUiStore((value) => value.notice)
  const dismiss = useUiStore((value) => value.dismiss)
  const setGlobalSettings = useUiStore((value) => value.setGlobalSettings)
  const setLogOpen = useUiStore((value) => value.setLogOpen)
  const logOpen = useUiStore((value) => value.logOpen)
  const appendLog = useUiStore((value) => value.appendLog)

  const [nav, setNav] = useState<NavId>('library')
  const [maximized, setMaximized] = useState(false)

  useEffect(() => {
    void init()
  }, [init])

  useEffect(() => {
    const offLog = window.sse.onLog((line) => appendLog(line))
    const offChange = window.sse.onChange((next) => {
      useUiStore.getState().applyState(next)
    })
    return () => {
      offLog()
      offChange()
    }
  }, [appendLog])

  useEffect(() => {
    void window.sse.window.isMaximized().then(setMaximized)
  }, [])

  const title =
    nav === 'library' ? 'Library' : nav === 'runtime' ? 'Runtime & appearance' : 'About'

  return (
    <>
      <div className="ambient" aria-hidden="true">
        <div className="ambient__orb ambient__orb--a" />
        <div className="ambient__orb ambient__orb--b" />
        <div className="ambient__orb ambient__orb--c" />
        <div className="ambient__grain" />
      </div>

      <div className="app-shell">
      <nav className="app-rail" aria-label="Primary">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.id}
            className="btn btn--icon"
            title={item.label}
            aria-current={nav === item.id}
            style={{
              background:
                nav === item.id
                  ? 'color-mix(in oklab, var(--md-sys-color-primary) 26%, transparent)'
                  : undefined,
              color:
                nav === item.id ? 'var(--md-sys-color-on-primary)' : undefined,
              borderRadius: 'var(--md-sys-shape-corner-large)'
            }}
            onClick={() => setNav(item.id)}
          >
            {item.icon}
          </button>
        ))}
        <div className="spacer" />
        <button
          className="btn btn--icon"
          title="Global settings"
          onClick={() => setGlobalSettings(true)}
        >
          <SettingsIcon size={22} />
        </button>
      </nav>

      <div className="app-content">
        <header className="app-bar">
          <div>
            <div className="app-bar__title">{title}</div>
            <div className="app-bar__subtitle">
              {state
                ? `${state.config.m_Apps.length} game(s) · ${state.payload.complete ? 'emulator ready' : 'emulator missing'}`
                : 'Loading…'}
            </div>
          </div>
          <div className="app-bar__actions">
            <Button
              variant="icon"
              title={logOpen ? 'Hide log' : 'Show log'}
              onClick={() => setLogOpen(!logOpen)}
            >
              <TerminalIcon size={20} />
            </Button>
          </div>
          <div className="window-controls">
            <button title="Minimise" onClick={() => void window.sse.window.minimize()}>
              ─
            </button>
            <button title="Maximise" onClick={() => void window.sse.window.toggleMaximize().then(setMaximized)}>
              {maximized ? '❐' : '☐'}
            </button>
            <button title="Close" data-danger onClick={() => void window.sse.window.close()}>
              <CloseIcon size={16} />
            </button>
          </div>
        </header>

        {loading ? (
          <div className="empty-state">Loading…</div>
        ) : nav === 'library' ? (
          <LibraryPage />
        ) : nav === 'runtime' ? (
          <RuntimePage />
        ) : (
          <AboutPage />
        )}

        {logOpen ? <LogPanel /> : null}
      </div>

      <GameEditor />
      <GlobalSettings />
      <Snackbar message={notice?.message ?? ''} error={notice?.error} onDismiss={dismiss} />
      </div>
    </>
  )
}
