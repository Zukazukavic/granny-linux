import { useEffect, useState } from 'react'
import { useUiStore } from '../state/store'
import { Button, Chip, Select, SettingRow, Slider, Switch, TextField } from '../components/ui'
import { CheckIcon, FolderIcon, LayersIcon, PaletteIcon, RefreshIcon, WarningIcon } from '../components/Icons'

export function RuntimePage(): JSX.Element {
  const state = useUiStore((value) => value.state)
  const saveSettings = useUiStore((value) => value.saveSettings)
  const refresh = useUiStore((value) => value.refresh)
  const notify = useUiStore((value) => value.notify)
  const [busy, setBusy] = useState(false)

  const settings = state?.settings
  const runtimes = state?.runtimes ?? []

  useEffect(() => {
    void refresh()
  }, [refresh])

  if (!settings || !state) return <div className="empty-state">Loading…</div>

  const updateRuntime = (patch: Partial<typeof settings.runtime>): void => {
    void saveSettings({ ...settings, runtime: { ...settings.runtime, ...patch } })
  }

  const activeRuntime =
    settings.runtime.kind === 'auto'
      ? runtimes.find((runtime) => runtime.kind === 'proton') ?? runtimes[0]
      : runtimes.find((runtime) => runtime.path === settings.runtime.protonPath) ??
        runtimes.find((runtime) => runtime.path === settings.runtime.winePath)

  return (
    <div className="scroll-area">
      <div className="stack" style={{ gap: 22 }}>
        <section>
          <h2 className="section-title">Windows runtime</h2>
          <p className="section-hint">
            The SmartSteamEmu loader is a Windows program. It is started through Proton (preferred) or
            plain Wine, exactly like a regular game.
          </p>

          <div className="glass glass--flat" style={{ padding: 18 }}>
            <div className="row" style={{ marginBottom: 14 }}>
              <LayersIcon size={20} />
              <div>
                <div className="list-item__title">Active runtime</div>
                <div className="list-item__support">
                  {activeRuntime
                    ? `${activeRuntime.label} — ${activeRuntime.path}`
                    : 'No runtime detected. Install Proton or Wine.'}
                </div>
              </div>
              <div className="spacer" />
              <Button
                variant="outlined"
                small
                onClick={async () => {
                  setBusy(true)
                  await refresh()
                  setBusy(false)
                  notify('Runtime list refreshed.')
                }}
              >
                <RefreshIcon size={16} /> {busy ? 'Scanning…' : 'Refresh'}
              </Button>
            </div>

            <div className="grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(240px, 1fr))' }}>
              <Select
                label="Runtime mode"
                value={settings.runtime.kind}
                options={[
                  { value: 'auto', label: 'Automatic (Proton first)' },
                  { value: 'proton', label: 'Proton' },
                  { value: 'wine', label: 'Wine' },
                  { value: 'custom', label: 'Custom command' }
                ]}
                onChange={(value) =>
                  updateRuntime({ kind: value as typeof settings.runtime.kind })
                }
              />
              <TextField
                label="Proton executable"
                value={settings.runtime.protonPath}
                placeholder="/…/steamapps/common/Proton 9.0/proton"
                mono
                onChange={(value) => updateRuntime({ protonPath: value })}
              />
              <TextField
                label="Wine executable"
                value={settings.runtime.winePath}
                placeholder="/usr/bin/wine"
                mono
                onChange={(value) => updateRuntime({ winePath: value })}
              />
              <TextField
                label="WINEPREFIX (Wine only)"
                value={settings.runtime.winePrefix}
                placeholder="~/.wine"
                mono
                onChange={(value) => updateRuntime({ winePrefix: value })}
              />
              <TextField
                label="Proton prefix (STEAM_COMPAT_DATA_PATH)"
                value={settings.runtime.compatDataPath}
                placeholder="~/.local/share/Steam/steamapps/compatdata/sse-linux"
                mono
                onChange={(value) => updateRuntime({ compatDataPath: value })}
              />
              <TextField
                label="Custom command"
                value={settings.runtime.customCommand}
                placeholder="wine {exe} {args}"
                mono
                onChange={(value) => updateRuntime({ customCommand: value })}
              />
            </div>

            {runtimes.length > 0 ? (
              <>
                <div className="divider" />
                <div className="list">
                  {runtimes.map((runtime) => (
                    <div className="list-item" key={runtime.path}>
                      <div className="list-item__text">
                        <div className="list-item__title">{runtime.label}</div>
                        <div className="list-item__support mono">{runtime.path}</div>
                      </div>
                      <Chip tone={runtime.kind === 'proton' ? 'ok' : 'outline'}>{runtime.kind}</Chip>
                      <Button
                        variant={activeRuntime?.path === runtime.path ? 'tonal' : 'outlined'}
                        small
                        onClick={() => {
                          if (runtime.kind === 'proton') {
                            updateRuntime({ kind: 'proton', protonPath: runtime.path })
                          } else {
                            updateRuntime({ kind: 'wine', winePath: runtime.path })
                          }
                        }}
                      >
                        {activeRuntime?.path === runtime.path ? <CheckIcon size={16} /> : null} Use
                      </Button>
                    </div>
                  ))}
                </div>
              </>
            ) : (
              <div className="banner banner--warn" style={{ marginTop: 14 }}>
                <WarningIcon />
                <div>
                  Proton is normally installed with Steam
                  (<code>steamapps/common/Proton *</code>). GE-Proton builds in your home directory are
                  detected as well.
                </div>
              </div>
            )}
          </div>
        </section>

        <section>
          <h2 className="section-title">SmartSteamEmu files</h2>
          <p className="section-hint">
            The folder that contains <code>SmartSteamLoader.exe</code>, <code>SmartSteamEmu.dll</code>{' '}
            and <code>SmartSteamEmu64.dll</code>.
          </p>
          <div className="glass glass--flat" style={{ padding: 18 }}>
            <div className="row">
              <TextField
                label="SmartSteamEmu folder"
                value={settings.sseFolder}
                placeholder={state.sseFolder || 'Auto detected'}
                mono
                onChange={(value) => void saveSettings({ ...settings, sseFolder: value })}
              />
              <Button
                variant="outlined"
                title="Select the SmartSteamEmu folder"
                onClick={async () => {
                  const folder = await window.sse.pickDirectory('Select the SmartSteamEmu folder')
                  if (!folder) return
                  await saveSettings({ ...settings, sseFolder: folder })
                  notify('SmartSteamEmu folder updated.')
                }}
              >
                <FolderIcon />
              </Button>
            </div>

            <div className="divider" />

            <div className="list">
              <SettingRow title="Emulator binaries" description={state.sseFolder || 'Not found'}>
                <Chip tone={state.payload.complete ? 'ok' : 'error'}>
                  {state.payload.complete ? 'Ready' : 'Missing'}
                </Chip>
              </SettingRow>
              <SettingRow title="Source">
                <Chip tone="outline">
                  {state.payload.source === 'bundled'
                    ? 'Bundled with the app'
                    : state.payload.source === 'user'
                      ? 'User folder'
                      : 'Not found'}
                </Chip>
              </SettingRow>
            </div>
          </div>
        </section>

        <section>
          <h2 className="section-title">Appearance</h2>
          <p className="section-hint">Material You colours and the spatial background treatment.</p>
          <div className="glass glass--flat" style={{ padding: 18 }}>
            <div className="list">
              <SettingRow title="Theme">
                <Select
                  value={settings.theme}
                  options={[
                    { value: 'system', label: 'Follow system' },
                    { value: 'dark', label: 'Dark' },
                    { value: 'light', label: 'Light' }
                  ]}
                  onChange={(value) =>
                    void saveSettings({ ...settings, theme: value as typeof settings.theme })
                  }
                />
              </SettingRow>
              <SettingRow title="Accent colour" description="Material You seed colour">
                <div className="row">
                  <PaletteIcon size={18} />
                  <div style={{ width: 180 }}>
                    <Slider
                      value={settings.seedColor}
                      min={0}
                      max={359}
                      onChange={(value) => void saveSettings({ ...settings, seedColor: value })}
                    />
                  </div>
                  <span className="mono">{settings.seedColor}°</span>
                </div>
              </SettingRow>
              <SettingRow title="Spatial background" description="Ambient light field behind the surfaces">
                <Switch
                  checked={settings.spatial}
                  onChange={(value) => void saveSettings({ ...settings, spatial: value })}
                />
              </SettingRow>
              <SettingRow title="Reduce motion" description="Disable animations and parallax">
                <Switch
                  checked={settings.reducedMotion}
                  onChange={(value) => void saveSettings({ ...settings, reducedMotion: value })}
                />
              </SettingRow>
              <SettingRow title="Show log panel" description="Keep the launcher output visible">
                <Switch
                  checked={settings.showLog}
                  onChange={(value) => void saveSettings({ ...settings, showLog: value })}
                />
              </SettingRow>
            </div>
          </div>
        </section>

        <section>
          <h2 className="section-title">Configuration file</h2>
          <div className="glass glass--flat" style={{ padding: 18 }}>
            <div className="row">
              <TextField
                label="config.xml"
                value={state.configPath}
                mono
                onChange={(value) => void saveSettings({ ...settings, configPath: value })}
              />
              <Button variant="outlined" onClick={() => void window.sse.openPath(state.configPath)}>
                Open folder
              </Button>
            </div>
            <p className="section-hint" style={{ marginTop: 12 }}>
              The file uses the same XML schema as the Windows launcher, so it can be shared between
              both installations.
            </p>
          </div>
        </section>
      </div>
    </div>
  )
}
