import { useEffect, useMemo, useState } from 'react'
import type { DlcEntry, GameEntry } from '@shared/types'
import { useUiStore } from '../state/store'
import { emptyGame, GAME_LANGUAGES, STEAM_ID_MODES } from '../lib/game'
import { Button, Checkbox, Dialog, Select, SettingRow, Switch, TabItem, Tabs, TextField, TriStateSwitch } from '../components/ui'
import { FolderIcon, PlusIcon, TrashIcon } from '../components/Icons'

const TABS: TabItem[] = [
  { id: 'general', label: 'Game' },
  { id: 'emulator', label: 'Emulator' },
  { id: 'dlc', label: 'DLC' },
  { id: 'networking', label: 'Networking' },
  { id: 'extra', label: 'Extra' },
  { id: 'patch', label: 'Direct Patch' }
]

/** Parses the "id = name" format used by most emulators. */
export function parseDlcList(text: string): DlcEntry[] {
  const entries: DlcEntry[] = []
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim()
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith(';')) continue
    const separator = trimmed.indexOf('=')
    if (separator <= 0) continue
    const id = trimmed.slice(0, separator).trim()
    const name = trimmed.slice(separator + 1).trim()
    if (!id) continue
    entries.push({ DlcId: id, DlcName: name || id, Disabled: false })
  }
  return entries
}

export function GameEditor(): JSX.Element | null {
  const editorOpen = useUiStore((value) => value.editorOpen)
  const editorGame = useUiStore((value) => value.editorGame)
  const closeEditor = useUiStore((value) => value.closeEditor)
  const upsertGame = useUiStore((value) => value.upsertGame)
  const notify = useUiStore((value) => value.notify)

  const [tab, setTab] = useState('general')
  const [draft, setDraft] = useState<GameEntry>(emptyGame())
  const [apiStatus, setApiStatus] = useState<string>('')
  const [dlcText, setDlcText] = useState('')

  useEffect(() => {
    if (editorOpen && editorGame) {
      setDraft({ ...emptyGame(), ...editorGame })
      setTab('general')
      setApiStatus('')
    }
  }, [editorOpen, editorGame])

  const update = <K extends keyof GameEntry>(key: K, value: GameEntry[K]): void => {
    setDraft((current) => ({ ...current, [key]: value }))
  }

  const save = async (): Promise<void> => {
    if (!draft.GameName.trim()) {
      notify('Please give the game a name.', true)
      return
    }
    await upsertGame(draft)
    notify(`Saved ${draft.GameName}.`)
    closeEditor()
  }

  const checkSteamApi = async (): Promise<void> => {
    const folder = draft.StartIn || (draft.Path ? draft.Path.replace(/\/[^/]*$/, '') : '')
    if (!folder) {
      notify('Select the game folder first.', true)
      return
    }
    const candidate = folder.endsWith('/') ? `${folder}steam_api.dll` : `${folder}/steam_api.dll`
    const status = await window.sse.verifySteamApi(candidate)
    setApiStatus(
      status.exists
        ? status.signed
          ? 'steam_api.dll is signed by Valve — ready to use.'
          : `steam_api.dll exists but is not signed by Valve${
              status.signers.length ? ` (${status.signers.slice(0, 2).join(', ')})` : ''
            }. Restore the original file.`
        : 'No steam_api.dll found next to the executable.'
    )
  }

  if (!editorOpen) return null

  const title = editorGame?.GameName ? `Game settings — ${editorGame.GameName}` : 'Add game'

  return (
    <Dialog
      open={editorOpen}
      title={title}
      onClose={closeEditor}
      width={980}
      footer={
        <>
          <Button variant="text" onClick={closeEditor}>
            Cancel
          </Button>
          <div className="spacer" />
          <Button variant="filled" onClick={() => void save()}>
            Save
          </Button>
        </>
      }
    >
      <Tabs items={TABS} active={tab} onChange={setTab} />

      <div style={{ paddingTop: 18 }}>
        {tab === 'general' ? (
          <div className="stack">
            <div className="grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(240px, 1fr))' }}>
              <TextField
                label="Game name"
                value={draft.GameName}
                onChange={(value) => update('GameName', value)}
              />
              <TextField
                label="Game AppID"
                value={String(draft.AppId)}
                placeholder="e.g. 730"
                mono
                onChange={(value) => update('AppId', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)}
              />
              <TextField
                label="Category"
                value={draft.Category}
                onChange={(value) => update('Category', value)}
              />
              <TextField
                label="Game parameter"
                value={draft.CommandLine}
                placeholder="-steam"
                onChange={(value) => update('CommandLine', value)}
              />
            </div>

            <div className="stack" style={{ gap: 8 }}>
              <div className="row">
                <TextField
                  label="Game executable"
                  value={draft.Path}
                  placeholder="/path/to/game.exe"
                  mono
                  onChange={(value) => update('Path', value)}
                />
                <Button
                  variant="outlined"
                  title="Select the game executable"
                  onClick={async () => {
                    const file = await window.sse.pickFile('Select the game executable', ['exe'])
                    if (file) {
                      update('Path', file)
                      if (!draft.StartIn) update('StartIn', file.replace(/\/[^/]*$/, ''))
                    }
                  }}
                >
                  <FolderIcon />
                </Button>
              </div>
              <div className="row">
                <TextField
                  label="Game folder (StartIn)"
                  value={draft.StartIn}
                  placeholder="/path/to/game"
                  mono
                  onChange={(value) => update('StartIn', value)}
                />
                <Button
                  variant="outlined"
                  title="Select the game folder"
                  onClick={async () => {
                    const folder = await window.sse.pickDirectory('Select the game folder')
                    if (folder) update('StartIn', folder)
                  }}
                >
                  <FolderIcon />
                </Button>
              </div>
              <div className="row">
                <TextField
                  label="Game icon"
                  value={draft.IconPath}
                  placeholder="/path/to/icon.png"
                  mono
                  onChange={(value) => update('IconPath', value)}
                />
                <Button
                  variant="outlined"
                  title="Select an icon"
                  onClick={async () => {
                    const file = await window.sse.pickFile('Select an icon', ['png', 'jpg', 'jpeg', 'ico'])
                    if (file) update('IconPath', file)
                  }}
                >
                  <FolderIcon />
                </Button>
              </div>
            </div>

            <div className="divider" />

            <div className="list">
              <SettingRow title="Use x64 launcher" description="Run SmartSteamLoader_x64.exe (64 bit games)">
                <Switch
                  checked={draft.Use64Launcher}
                  onChange={(value) => update('Use64Launcher', value)}
                />
              </SettingRow>
              <SettingRow
                title="Inject SmartSteamEmu"
                description="Inject the emulator instead of waiting for the game to load it"
              >
                <Switch checked={draft.InjectDll} onChange={(value) => update('InjectDll', value)} />
              </SettingRow>
              <SettingRow title="Persist loader" description="Keep the loader running after the game exits">
                <Switch checked={draft.Persist} onChange={(value) => update('Persist', value)} />
              </SettingRow>
              <SettingRow title="Disable Game Coordinator">
                <Switch checked={draft.DisableGC} onChange={(value) => update('DisableGC', value)} />
              </SettingRow>
              <SettingRow title="Fail on non existence stats">
                <Switch
                  checked={draft.FailOnNonExistenceStats}
                  onChange={(value) => update('FailOnNonExistenceStats', value)}
                />
              </SettingRow>
              <SettingRow title="Subscribe to all DLCs by default">
                <Switch
                  checked={draft.DefaultDlcSubscribed}
                  onChange={(value) => update('DefaultDlcSubscribed', value)}
                />
              </SettingRow>
            </div>

            <div className="row">
              <Button variant="outlined" small onClick={() => void checkSteamApi()}>
                Check steam_api.dll
              </Button>
              {apiStatus ? (
                <span style={{ fontSize: 12, color: 'var(--md-sys-color-on-surface-variant)' }}>
                  {apiStatus}
                </span>
              ) : null}
            </div>
          </div>
        ) : null}

        {tab === 'emulator' ? (
          <div className="stack">
            <div className="grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(240px, 1fr))' }}>
              <TextField
                label="Persona name"
                value={draft.PersonaName}
                placeholder="Use global setting"
                onChange={(value) => update('PersonaName', value)}
              />
              <Select
                label="Steam ID generation"
                value={draft.SteamIdGeneration}
                options={[
                  { value: '', label: 'Use global setting' },
                  ...STEAM_ID_MODES.map((mode) => ({ value: mode, label: mode }))
                ]}
                onChange={(value) => update('SteamIdGeneration', value)}
              />
              <TextField
                label="Manual Steam ID"
                value={String(draft.ManualSteamId)}
                mono
                onChange={(value) => update('ManualSteamId', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)}
              />
              <Select
                label="Game language"
                value={draft.Language}
                options={[
                  { value: '', label: 'Use global setting' },
                  ...GAME_LANGUAGES.map((language) => ({ value: language, label: language }))
                ]}
                onChange={(value) => update('Language', value)}
              />
              <TextField
                label="Quick join hotkey"
                value={draft.QuickJoinHotkey}
                placeholder="Use global setting"
                onChange={(value) => update('QuickJoinHotkey', value)}
              />
              <TextField
                label="Remote storage path"
                value={draft.RemoteStoragePath}
                placeholder="Use global setting"
                mono
                onChange={(value) => update('RemoteStoragePath', value)}
              />
            </div>

            <div className="divider" />

            <div className="list">
              <SettingRow title="Automatically join invite">
                <TriStateSwitch value={draft.AutomaticallyJoinInvite} onChange={(value) => update('AutomaticallyJoinInvite', value)} />
              </SettingRow>
              <SettingRow title="Low violence">
                <TriStateSwitch value={draft.LowViolence} onChange={(value) => update('LowViolence', value)} />
              </SettingRow>
              <SettingRow title="Storage on Appdata">
                <TriStateSwitch value={draft.StorageOnAppdata} onChange={(value) => update('StorageOnAppdata', value)} />
              </SettingRow>
              <SettingRow title="Separate storage by name">
                <TriStateSwitch
                  value={draft.SeparateStorageByName}
                  onChange={(value) => update('SeparateStorageByName', value)}
                />
              </SettingRow>
              <SettingRow title="Secured server">
                <TriStateSwitch value={draft.SecuredServer} onChange={(value) => update('SecuredServer', value)} />
              </SettingRow>
              <SettingRow title="Disable friend list">
                <TriStateSwitch
                  value={draft.DisableFriendList}
                  onChange={(value) => update('DisableFriendList', value)}
                />
              </SettingRow>
              <SettingRow title="Disable leaderboard">
                <TriStateSwitch
                  value={draft.DisableLeaderboard}
                  onChange={(value) => update('DisableLeaderboard', value)}
                />
              </SettingRow>
              <SettingRow title="Enable HTTP">
                <TriStateSwitch value={draft.EnableHTTP} onChange={(value) => update('EnableHTTP', value)} />
              </SettingRow>
              <SettingRow title="Enable in-game voice">
                <TriStateSwitch
                  value={draft.EnableInGameVoice}
                  onChange={(value) => update('EnableInGameVoice', value)}
                />
              </SettingRow>
              <SettingRow title="Enable lobby filter">
                <TriStateSwitch
                  value={draft.EnableLobbyFilter}
                  onChange={(value) => update('EnableLobbyFilter', value)}
                />
              </SettingRow>
              <SettingRow title="Enable VR">
                <TriStateSwitch value={draft.VR} onChange={(value) => update('VR', value)} />
              </SettingRow>
              <SettingRow title="Steam offline mode">
                <TriStateSwitch value={draft.Offline} onChange={(value) => update('Offline', value)} />
              </SettingRow>
            </div>
          </div>
        ) : null}

        {tab === 'dlc' ? (
          <div className="stack">
            <Checkbox
              checked={draft.DefaultDlcSubscribed}
              label="Subscribe to all DLCs by default"
              onChange={(value) => update('DefaultDlcSubscribed', value)}
            />
            <div className="divider" />
            <div className="list glass" style={{ padding: 8 }}>
              {draft.DlcList.length === 0 ? (
                <div className="list-item__support" style={{ padding: 12 }}>
                  No DLC entries yet.
                </div>
              ) : (
                draft.DlcList.map((dlc, index) => (
                  <div className="list-item" key={`${dlc.DlcId}-${index}`}>
                    <div className="list-item__text">
                      <div className="list-item__title">{dlc.DlcName || dlc.DlcId}</div>
                      <div className="list-item__support">{dlc.DlcId}</div>
                    </div>
                    <Button
                      variant="icon"
                      title="Remove"
                      onClick={() =>
                        update(
                          'DlcList',
                          draft.DlcList.filter((_, position) => position !== index)
                        )
                      }
                    >
                      <TrashIcon size={18} />
                    </Button>
                  </div>
                ))
              )}
            </div>
            <div className="row row--wrap">
              <Button
                variant="outlined"
                small
                onClick={() => {
                  const id = window.prompt('DLC id')
                  if (!id) return
                  const name = window.prompt('DLC name', id) ?? id
                  update('DlcList', [...draft.DlcList, { DlcId: id, DlcName: name, Disabled: false }])
                }}
              >
                <PlusIcon size={16} /> Add DLC
              </Button>
              <Button
                variant="outlined"
                small
                onClick={async () => {
                  const text = await window.sse.readClipboard()
                  const parsed = parseDlcList(text)
                  if (parsed.length === 0) {
                    notify('The clipboard does not contain a DLC list.', true)
                    return
                  }
                  const existing = new Set(draft.DlcList.map((entry) => entry.DlcId))
                  const merged = [
                    ...draft.DlcList,
                    ...parsed.filter((entry) => !existing.has(entry.DlcId))
                  ]
                  update('DlcList', merged)
                  notify(`Imported ${merged.length - draft.DlcList.length} DLC entry/entries.`)
                }}
              >
                Import from clipboard
              </Button>
              <Button
                variant="text"
                small
                onClick={() => {
                  const parsed = parseDlcList(dlcText)
                  if (parsed.length === 0) {
                    notify('No valid "id = name" lines found.', true)
                    return
                  }
                  const existing = new Set(draft.DlcList.map((entry) => entry.DlcId))
                  update('DlcList', [
                    ...draft.DlcList,
                    ...parsed.filter((entry) => !existing.has(entry.DlcId))
                  ])
                  notify(`Added ${parsed.length} DLC entry/entries.`)
                }}
              >
                Add pasted entries
              </Button>
            </div>
            <TextField
              label="DLC list (one 'id = name' per line)"
              multiline
              rows={4}
              mono
              value={dlcText}
              onChange={setDlcText}
              placeholder={'src103582791433980119 = Payday 2 Community'}
            />
          </div>
        ) : null}

        {tab === 'networking' ? (
          <div className="stack">
            <div className="grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))' }}>
              <TextField
                label="Port"
                value={String(draft.ListenPort)}
                mono
                onChange={(value) => update('ListenPort', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)}
              />
              <TextField
                label="Maximum port"
                value={String(draft.MaximumPort)}
                mono
                onChange={(value) => update('MaximumPort', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)}
              />
              <TextField
                label="Discovery interval"
                value={String(draft.DiscoveryInterval)}
                mono
                onChange={(value) =>
                  update('DiscoveryInterval', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)
                }
              />
              <TextField
                label="Max connection"
                value={String(draft.MaximumConnection)}
                mono
                onChange={(value) =>
                  update('MaximumConnection', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)
                }
              />
            </div>
            <p className="section-hint">
              Use <strong>-1</strong> to inherit the global networking settings.
            </p>
            <div className="list">
              <SettingRow title="Broadcast / partner IP">
                <Button
                  variant="outlined"
                  small
                  onClick={async () => {
                    const address = window.prompt('Broadcast address')
                    if (address) update('BroadcastAddress', [...draft.BroadcastAddress, address])
                  }}
                >
                  <PlusIcon size={16} /> Add address
                </Button>
              </SettingRow>
            </div>
            <div className="list glass" style={{ padding: 8 }}>
              {draft.BroadcastAddress.length === 0 ? (
                <div className="list-item__support" style={{ padding: 12 }}>
                  No broadcast addresses – the global list is used.
                </div>
              ) : (
                draft.BroadcastAddress.map((address, index) => (
                  <div className="list-item" key={`${address}-${index}`}>
                    <div className="list-item__text">
                      <div className="list-item__title mono">{address}</div>
                    </div>
                    <Button
                      variant="icon"
                      title="Remove"
                      onClick={() =>
                        update(
                          'BroadcastAddress',
                          draft.BroadcastAddress.filter((_, position) => position !== index)
                        )
                      }
                    >
                      <TrashIcon size={18} />
                    </Button>
                  </div>
                ))
              )}
            </div>
          </div>
        ) : null}

        {tab === 'extra' ? (
          <div className="stack">
            <div className="list">
              <SettingRow title="Enable debug logging">
                <TriStateSwitch
                  value={draft.EnableDebugLogging}
                  onChange={(value) => update('EnableDebugLogging', value)}
                />
              </SettingRow>
              <SettingRow title="Enable overlay">
                <TriStateSwitch value={draft.EnableOverlay} onChange={(value) => update('EnableOverlay', value)} />
              </SettingRow>
              <SettingRow title="Enable online play">
                <TriStateSwitch
                  value={draft.EnableOnlinePlay}
                  onChange={(value) => update('EnableOnlinePlay', value)}
                />
              </SettingRow>
              <SettingRow title="Overlay reference count hook">
                <Switch
                  checked={draft.EnableHookRefCount}
                  onChange={(value) => update('EnableHookRefCount', value)}
                />
              </SettingRow>
            </div>
            <TextField
              label="Online key"
              value={draft.OnlineKey}
              placeholder="Use global setting"
              onChange={(value) => update('OnlineKey', value)}
            />
            <TextField
              label="Extra [SmartSteamEmu] settings"
              multiline
              rows={8}
              mono
              value={draft.Extras}
              placeholder={'RandomItemAwards = 1'}
              onChange={(value) => update('Extras', value)}
            />
            <p className="section-hint">
              These lines are written verbatim into the <code>[SmartSteamEmu]</code> section of
              <code> launcher.ini</code>.
            </p>
          </div>
        ) : null}

        {tab === 'patch' ? (
          <div className="stack">
            <p className="section-hint">
              Direct patches use the format <code>ModuleName.ext=Location;OriginalValue;PatchValue</code>.
            </p>
            <div className="list glass" style={{ padding: 8 }}>
              {draft.DirectPatchList.length === 0 ? (
                <div className="list-item__support" style={{ padding: 12 }}>
                  No direct patches.
                </div>
              ) : (
                draft.DirectPatchList.map((patch, index) => (
                  <div className="list-item" key={`${patch}-${index}`}>
                    <div className="list-item__text">
                      <div className="list-item__title mono">{patch}</div>
                    </div>
                    <Button
                      variant="icon"
                      title="Remove"
                      onClick={() =>
                        update(
                          'DirectPatchList',
                          draft.DirectPatchList.filter((_, position) => position !== index)
                        )
                      }
                    >
                      <TrashIcon size={18} />
                    </Button>
                  </div>
                ))
              )}
            </div>
            <Button
              variant="outlined"
              small
              onClick={() => {
                const entry = window.prompt('ModuleName.ext=Location;OriginalValue;PatchValue')
                if (entry) update('DirectPatchList', [...draft.DirectPatchList, entry])
              }}
            >
              <PlusIcon size={16} /> Add patch
            </Button>
          </div>
        ) : null}
      </div>
    </Dialog>
  )
}

/** Preview of the generated launcher.ini – used by the runtime page. */
export function IniPreview({ game }: { game: GameEntry }): JSX.Element {
  const [content, setContent] = useState('')
  useEffect(() => {
    let cancelled = false
    void window.sse.previewIni(game).then((text) => {
      if (!cancelled) setContent(text)
    })
    return () => {
      cancelled = true
    }
  }, [game])

  const lines = useMemo(() => content.split('\r\n'), [content])

  return (
    <pre className="mono" style={{ margin: 0, whiteSpace: 'pre-wrap' }}>
      {lines.map((line, index) => (
        <div key={index} style={{ color: line.startsWith('[') ? 'var(--md-sys-color-primary)' : undefined }}>
          {line}
        </div>
      ))}
    </pre>
  )
}
