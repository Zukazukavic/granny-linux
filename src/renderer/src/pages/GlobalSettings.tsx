import { useEffect, useState } from 'react'
import type { GlobalConfig } from '@shared/types'
import { useUiStore } from '../state/store'
import { GAME_LANGUAGES, STEAM_ID_MODES } from '../lib/game'
import { Button, Checkbox, Dialog, Select, SettingRow, Switch, TabItem, Tabs, TextField } from '../components/ui'
import { FolderIcon, PlusIcon, TrashIcon } from '../components/Icons'

const TABS: TabItem[] = [
  { id: 'basic', label: 'Basic' },
  { id: 'advanced', label: 'Advanced' },
  { id: 'networking', label: 'Networking' },
  { id: 'master', label: 'Master server' },
  { id: 'players', label: 'Player management' }
]

export function GlobalSettings(): JSX.Element | null {
  const open = useUiStore((value) => value.globalSettingsOpen)
  const setOpen = useUiStore((value) => value.setGlobalSettings)
  const state = useUiStore((value) => value.state)
  const saveConfig = useUiStore((value) => value.saveConfig)
  const notify = useUiStore((value) => value.notify)

  const [tab, setTab] = useState('basic')
  const [draft, setDraft] = useState<GlobalConfig | null>(null)

  useEffect(() => {
    if (open && state) {
      setDraft({ ...state.config, m_Apps: [...state.config.m_Apps] })
      setTab('basic')
    }
  }, [open, state])

  if (!open || !draft) return null

  const update = <K extends keyof GlobalConfig>(key: K, value: GlobalConfig[K]): void => {
    setDraft((current) => (current ? { ...current, [key]: value } : current))
  }

  const save = async (): Promise<void> => {
    await saveConfig(draft)
    notify('Global settings saved.')
    setOpen(false)
  }

  return (
    <Dialog
      open={open}
      title="Global settings"
      onClose={() => setOpen(false)}
      width={900}
      footer={
        <>
          <Button variant="text" onClick={() => setOpen(false)}>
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
        {tab === 'basic' ? (
          <div className="stack">
            <div className="grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(230px, 1fr))' }}>
              <TextField
                label="Name"
                value={draft.PersonaName}
                onChange={(value) => update('PersonaName', value)}
              />
              <Select
                label="Steam ID"
                value={draft.SteamIdGeneration}
                options={[
                  ...STEAM_ID_MODES.map((mode) => ({ value: mode, label: mode })),
                  ...(draft.SteamIdGeneration !== 'Manual' &&
                  !STEAM_ID_MODES.includes(draft.SteamIdGeneration)
                    ? [{ value: draft.SteamIdGeneration, label: draft.SteamIdGeneration }]
                    : [])
                ]}
                onChange={(value) => {
                  update('SteamIdGeneration', value)
                  if (value !== 'Manual') update('ManualSteamId', 0)
                }}
              />
              <TextField
                label="Manual Steam ID"
                value={String(draft.ManualSteamId)}
                mono
                onChange={(value) => update('ManualSteamId', Number.parseInt(value.replace(/\D/g, ''), 10) || 0)}
              />
              <Select
                label="Language"
                value={draft.Language}
                options={GAME_LANGUAGES.map((language) => ({ value: language, label: language }))}
                onChange={(value) => update('Language', value)}
              />
              <Select
                label="Overlay"
                value={String(draft.EnableOverlay)}
                options={[
                  { value: 'true', label: 'True' },
                  { value: 'false', label: 'False' }
                ]}
                onChange={(value) => update('EnableOverlay', value === 'true')}
              />
              <Select
                label="Online play"
                value={String(draft.EnableOnlinePlay)}
                options={[
                  { value: 'true', label: 'True' },
                  { value: 'false', label: 'False' }
                ]}
                onChange={(value) => update('EnableOnlinePlay', value === 'true')}
              />
              <TextField
                label="Overlay language"
                value={draft.OverlayLanguage}
                placeholder="English"
                onChange={(value) => update('OverlayLanguage', value)}
              />
              <TextField
                label="Screenshot hotkey"
                value={draft.OverlayScreenshotHotkey}
                placeholder="F12"
                onChange={(value) => update('OverlayScreenshotHotkey', value)}
              />
              <TextField
                label="Quick join hotkey"
                value={draft.QuickJoinHotkey}
                placeholder="SHIFT + TAB"
                onChange={(value) => update('QuickJoinHotkey', value)}
              />
            </div>

            <div className="row">
              <TextField
                label="Avatar"
                value={draft.AvatarPath}
                mono
                onChange={(value) => update('AvatarPath', value)}
              />
              <Button
                variant="outlined"
                title="Select an avatar"
                onClick={async () => {
                  const file = await window.sse.pickFile('Select an avatar', ['png'])
                  if (file) update('AvatarPath', file)
                }}
              >
                <FolderIcon />
              </Button>
            </div>

            <div className="divider" />

            <div className="list">
              <SettingRow title="Paranoid mode" description="Warn when the Steam client is running">
                <Switch
                  checked={draft.ParanoidMode}
                  onChange={(value) => update('ParanoidMode', value)}
                />
              </SettingRow>
              <SettingRow title="Hide to tray" description="Keep the launcher in the notification area">
                <Switch checked={draft.HideToTray} onChange={(value) => update('HideToTray', value)} />
              </SettingRow>
              <SettingRow title="Hide missing shortcut" description="Hide games whose executable is gone">
                <Switch
                  checked={draft.HideMissingShortcut}
                  onChange={(value) => update('HideMissingShortcut', value)}
                />
              </SettingRow>
            </div>
          </div>
        ) : null}

        {tab === 'advanced' ? (
          <div className="stack">
            <div className="list">
              <SettingRow title="Enable log" description="Write SmartSteamEmu.log next to the emulator">
                <Switch checked={draft.EnableLog} onChange={(value) => update('EnableLog', value)} />
              </SettingRow>
              <SettingRow title="Empty log before starting application">
                <Checkbox
                  checked={draft.CleanLog}
                  label=""
                  onChange={(value) => update('CleanLog', value)}
                />
              </SettingRow>
              <SettingRow title="Automatically join invite">
                <Switch
                  checked={draft.AutomaticallyJoinInvite}
                  onChange={(value) => update('AutomaticallyJoinInvite', value)}
                />
              </SettingRow>
              <SettingRow title="Storage on Appdata">
                <Switch
                  checked={draft.StorageOnAppdata}
                  onChange={(value) => update('StorageOnAppdata', value)}
                />
              </SettingRow>
              <SettingRow title="Separate storage by name">
                <Switch
                  checked={draft.SeparateStorageByName}
                  onChange={(value) => update('SeparateStorageByName', value)}
                />
              </SettingRow>
              <SettingRow title="Secured server">
                <Switch
                  checked={draft.SecuredServer}
                  onChange={(value) => update('SecuredServer', value)}
                />
              </SettingRow>
              <SettingRow title="Disable friend list">
                <Switch
                  checked={draft.DisableFriendList}
                  onChange={(value) => update('DisableFriendList', value)}
                />
              </SettingRow>
              <SettingRow title="Disable leaderboard">
                <Switch
                  checked={draft.DisableLeaderboard}
                  onChange={(value) => update('DisableLeaderboard', value)}
                />
              </SettingRow>
              <SettingRow title="Enable HTTP">
                <Switch checked={draft.EnableHTTP} onChange={(value) => update('EnableHTTP', value)} />
              </SettingRow>
              <SettingRow title="Enable in-game voice">
                <Switch
                  checked={draft.EnableInGameVoice}
                  onChange={(value) => update('EnableInGameVoice', value)}
                />
              </SettingRow>
              <SettingRow title="Enable lobby filter">
                <Switch
                  checked={draft.EnableLobbyFilter}
                  onChange={(value) => update('EnableLobbyFilter', value)}
                />
              </SettingRow>
              <SettingRow title="Enable VR">
                <Switch checked={draft.EnableVR} onChange={(value) => update('EnableVR', value)} />
              </SettingRow>
              <SettingRow title="Steam offline mode">
                <Switch checked={draft.Offline} onChange={(value) => update('Offline', value)} />
              </SettingRow>
              <SettingRow title="Allow anyone to connect">
                <Switch
                  checked={draft.AllowAnyoneConnect}
                  onChange={(value) => update('AllowAnyoneConnect', value)}
                />
              </SettingRow>
            </div>

            <div className="grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(230px, 1fr))' }}>
              <TextField
                label="Mark log hotkey"
                value={draft.MarkLogHotkey}
                placeholder="CTRL + ALT + M"
                onChange={(value) => update('MarkLogHotkey', value)}
              />
              <TextField
                label="Log filter"
                value={draft.LogFilter}
                placeholder="User Logged On"
                onChange={(value) => update('LogFilter', value)}
              />
              <TextField
                label="Online key"
                value={draft.OnlineKey}
                onChange={(value) => update('OnlineKey', value)}
              />
              <TextField
                label="Admin password"
                value={draft.AdminPass}
                onChange={(value) => update('AdminPass', value)}
              />
            </div>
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

            <div className="divider" />

            <div className="list">
              <SettingRow title="Broadcast / partner IP">
                <Button
                  variant="outlined"
                  small
                  onClick={() => {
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
                  No broadcast addresses.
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

        {tab === 'master' ? (
          <div className="stack">
            <p className="section-hint">Master servers are queried for game servers (IP:Port).</p>
            <div className="list">
              <SettingRow title="Master server">
                <Button
                  variant="outlined"
                  small
                  onClick={() => {
                    const address = window.prompt('IP:Port')
                    if (address) update('MasterServerAddress', [...draft.MasterServerAddress, address])
                  }}
                >
                  <PlusIcon size={16} /> Add server
                </Button>
              </SettingRow>
            </div>
            <div className="list glass" style={{ padding: 8 }}>
              {draft.MasterServerAddress.length === 0 ? (
                <div className="list-item__support" style={{ padding: 12 }}>
                  No master servers configured.
                </div>
              ) : (
                draft.MasterServerAddress.map((address, index) => (
                  <div className="list-item" key={`${address}-${index}`}>
                    <div className="list-item__text">
                      <div className="list-item__title mono">{address}</div>
                    </div>
                    <Button
                      variant="icon"
                      title="Remove"
                      onClick={() =>
                        update(
                          'MasterServerAddress',
                          draft.MasterServerAddress.filter((_, position) => position !== index)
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

        {tab === 'players' ? (
          <div className="stack">
            <div className="list">
              <SettingRow title="Allow anyone to connect">
                <Switch
                  checked={draft.AllowAnyoneConnect}
                  onChange={(value) => update('AllowAnyoneConnect', value)}
                />
              </SettingRow>
            </div>
            <TextField
              label="Admin password"
              value={draft.AdminPass}
              onChange={(value) => update('AdminPass', value)}
            />
            <div className="list">
              <SettingRow title="Ban list">
                <Button
                  variant="outlined"
                  small
                  onClick={() => {
                    const steamId = window.prompt('Steam ID')
                    if (steamId) update('BanList', [...draft.BanList, steamId])
                  }}
                >
                  <PlusIcon size={16} /> Ban Steam ID
                </Button>
              </SettingRow>
            </div>
            <div className="list glass" style={{ padding: 8 }}>
              {draft.BanList.length === 0 ? (
                <div className="list-item__support" style={{ padding: 12 }}>
                  Nobody is banned.
                </div>
              ) : (
                draft.BanList.map((steamId, index) => (
                  <div className="list-item" key={`${steamId}-${index}`}>
                    <div className="list-item__text">
                      <div className="list-item__title mono">{steamId}</div>
                    </div>
                    <Button
                      variant="icon"
                      title="Remove"
                      onClick={() =>
                        update(
                          'BanList',
                          draft.BanList.filter((_, position) => position !== index)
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
      </div>
    </Dialog>
  )
}
