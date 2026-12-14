import { useEffect, useMemo, useState } from 'react'
import type { GameEntry } from '@shared/types'
import { useUiStore } from '../state/store'
import { emptyGame } from '../lib/game'
import { Button, Chip, TextField } from '../components/ui'
import {
  EditIcon,
  ExternalIcon,
  FolderIcon,
  PlayIcon,
  PlusIcon,
  SearchIcon,
  SteamIcon,
  TrashIcon,
  WarningIcon
} from '../components/Icons'

/** Reads a local image and returns it as a data URL. */
function useImageDataUrl(path: string): string {
  const [url, setUrl] = useState('')
  useEffect(() => {
    let cancelled = false
    if (!path) {
      setUrl('')
      return
    }
    void window.sse.dataUrl(path).then((result) => {
      if (!cancelled) setUrl(result)
    })
    return () => {
      cancelled = true
    }
  }, [path])
  return url
}

function GameCard({
  game,
  onLaunch,
  onEdit,
  onDelete,
  onOpenFolder
}: {
  game: GameEntry
  onLaunch: (game: GameEntry) => void
  onEdit: (game: GameEntry) => void
  onDelete: (game: GameEntry) => void
  onOpenFolder: (game: GameEntry) => void
}): JSX.Element {
  const iconUrl = useImageDataUrl(game.IconPath)
  const [menuOpen, setMenuOpen] = useState(false)

  return (
    <article className="game-card glass glass--hover spatial-card">
      <div className="spatial-card__inner" style={{ display: 'flex', flexDirection: 'column', height: '100%' }}>
        <div className="game-card__media spatial-card__media">
          {iconUrl ? (
            <img src={iconUrl} alt="" />
          ) : (
            <span className="game-card__media--empty">{game.GameName.slice(0, 2).toUpperCase()}</span>
          )}
        </div>
        <div className="game-card__body">
          <div className="game-card__title">{game.GameName || 'Unnamed game'}</div>
          <div className="game-card__meta">
            <Chip tone="outline">AppID {game.AppId}</Chip>
            {game.Use64Launcher ? <Chip tone="outline">x64</Chip> : null}
            {game.InjectDll ? <Chip tone="outline">Inject</Chip> : null}
            {game.Category ? <Chip tone="outline">{game.Category}</Chip> : null}
          </div>
          <div className="row" style={{ marginTop: 4 }}>
            <Button variant="filled" small onClick={() => onLaunch(game)}>
              <PlayIcon size={16} /> Launch
            </Button>
            <Button variant="outlined" small onClick={() => onEdit(game)}>
              <EditIcon size={16} /> Edit
            </Button>
            <div className="spacer" />
            <Button
              variant="icon"
              title="More actions"
              onClick={() => setMenuOpen((value) => !value)}
            >
              ⋮
            </Button>
          </div>
          {menuOpen ? (
            <div className="list glass" style={{ padding: 6 }}>
              <button
                className="list-item"
                style={{ width: '100%', background: 'none', border: 'none', cursor: 'pointer' }}
                onClick={() => {
                  setMenuOpen(false)
                  onOpenFolder(game)
                }}
              >
                <FolderIcon size={18} />
                <span className="list-item__text">
                  <span className="list-item__title">Open game folder</span>
                </span>
              </button>
              <button
                className="list-item"
                style={{ width: '100%', background: 'none', border: 'none', cursor: 'pointer' }}
                onClick={() => {
                  setMenuOpen(false)
                  onDelete(game)
                }}
              >
                <TrashIcon size={18} />
                <span className="list-item__text">
                  <span className="list-item__title">Remove from library</span>
                </span>
              </button>
            </div>
          ) : null}
        </div>
      </div>
    </article>
  )
}

export function LibraryPage(): JSX.Element {
  const state = useUiStore((value) => value.state)
  const search = useUiStore((value) => value.search)
  const setSearch = useUiStore((value) => value.setSearch)
  const openEditor = useUiStore((value) => value.openEditor)
  const removeGame = useUiStore((value) => value.removeGame)
  const launch = useUiStore((value) => value.launch)
  const notify = useUiStore((value) => value.notify)
  const [importing, setImporting] = useState(false)

  const games = state?.config.m_Apps ?? []

  const filtered = useMemo(() => {
    const needle = search.trim().toLowerCase()
    if (!needle) return games
    return games.filter(
      (game) =>
        game.GameName.toLowerCase().includes(needle) ||
        String(game.AppId).includes(needle) ||
        game.Category.toLowerCase().includes(needle)
    )
  }, [games, search])

  const importFromSteam = async (): Promise<void> => {
    setImporting(true)
    try {
      const library = await window.sse.scanSteam()
      if (!library || library.games.length === 0) {
        notify('No Steam games were found on this system.', true)
        return
      }
      const known = new Set(games.map((game) => game.AppId))
      let added = 0
      for (const steamGame of library.games) {
        if (known.has(Number(steamGame.appId))) continue
        const entry: GameEntry = {
          ...emptyGame(),
          GameName: steamGame.name,
          AppId: Number(steamGame.appId),
          Path: steamGame.exePath,
          StartIn: steamGame.installPath,
          IconPath: steamGame.iconPath,
          Use64Launcher: false
        }
        await window.sse.upsertGame(entry)
        added++
      }
      notify(added > 0 ? `Imported ${added} game(s) from Steam.` : 'All Steam games are already in the library.')
    } finally {
      setImporting(false)
    }
  }

  if (!state) return <div className="empty-state">Loading…</div>

  const payloadMissing = !state.payload.complete
  const noRuntime = state.runtimes.length === 0

  return (
    <div className="scroll-area">
      {payloadMissing ? (
        <div className="banner banner--error" style={{ marginBottom: 18 }}>
          <WarningIcon />
          <div>
            <strong>The SmartSteamEmu binaries were not found.</strong>
            <div style={{ marginTop: 4 }}>
              Open <em>Runtime</em> and point the launcher at the folder that contains
              <code> SmartSteamLoader.exe</code> and <code>SmartSteamEmu.dll</code>.
            </div>
          </div>
          <div className="spacer" />
          <Button variant="tonal" small onClick={() => useUiStore.getState().setRuntimeOpen(true)}>
            Open runtime settings
          </Button>
        </div>
      ) : null}

      {noRuntime && !payloadMissing ? (
        <div className="banner banner--warn" style={{ marginBottom: 18 }}>
          <WarningIcon />
          <div>
            <strong>No Wine or Proton installation was detected.</strong>
            <div style={{ marginTop: 4 }}>
              Install Proton from Steam or plain Wine, then refresh the runtime list.
            </div>
          </div>
          <div className="spacer" />
          <Button variant="tonal" small onClick={() => useUiStore.getState().setRuntimeOpen(true)}>
            Open runtime settings
          </Button>
        </div>
      ) : null}

      <div className="row" style={{ marginBottom: 20 }}>
        <div style={{ maxWidth: 360, flex: 1 }}>
          <TextField
            value={search}
            placeholder="Search games or AppIDs"
            onChange={setSearch}
          />
        </div>
        <div className="spacer" />
        <Button variant="outlined" onClick={() => void importFromSteam()} disabled={importing}>
          <SteamIcon size={18} /> {importing ? 'Importing…' : 'Import from Steam'}
        </Button>
        <Button variant="filled" onClick={() => openEditor(emptyGame())}>
          <PlusIcon size={18} /> Add game
        </Button>
      </div>

      {filtered.length === 0 ? (
        <div className="empty-state">
          <div className="empty-state__icon">
            <SearchIcon size={30} />
          </div>
          <div className="section-title">
            {games.length === 0 ? 'Your library is empty' : 'Nothing matches your search'}
          </div>
          <p className="section-hint" style={{ maxWidth: 460 }}>
            {games.length === 0
              ? 'Add a game manually or import the games that are already installed on this system. The AppID can be found in the Steam store URL of the game.'
              : 'Try a different name or AppID.'}
          </p>
          {games.length === 0 ? (
            <Button variant="tonal" onClick={() => openEditor(emptyGame())}>
              <PlusIcon size={18} /> Add your first game
            </Button>
          ) : null}
        </div>
      ) : (
        <div className="game-grid">
          {filtered.map((game) => (
            <GameCard
              key={`${game.GameName}-${game.AppId}`}
              game={game}
              onLaunch={(entry) => void launch(entry)}
              onEdit={openEditor}
              onDelete={(entry) => {
                void removeGame(entry)
                notify(`Removed ${entry.GameName}.`)
              }}
              onOpenFolder={(entry) => {
                const folder = entry.StartIn || entry.Path
                if (folder) void window.sse.openPath(folder)
              }}
            />
          ))}
        </div>
      )}

      {games.length > 0 ? (
        <div className="row" style={{ marginTop: 26, color: 'var(--md-sys-color-on-surface-variant)' }}>
          <ExternalIcon size={16} />
          <span style={{ fontSize: 12 }}>
            {games.length} game(s) · configuration is stored in {state.configPath}
          </span>
        </div>
      ) : null}
    </div>
  )
}
