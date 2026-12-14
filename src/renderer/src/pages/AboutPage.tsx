import { useUiStore } from '../state/store'
import { Button, Chip } from '../components/ui'
import { ExternalIcon, InfoIcon } from '../components/Icons'

export function AboutPage(): JSX.Element {
  const state = useUiStore((value) => value.state)

  return (
    <div className="scroll-area">
      <div className="stack" style={{ gap: 22, maxWidth: 860 }}>
        <section className="glass glass--flat" style={{ padding: 24 }}>
          <div className="row" style={{ alignItems: 'flex-start' }}>
            <div className="empty-state__icon" style={{ width: 56, height: 56 }}>
              <InfoIcon size={28} />
            </div>
            <div>
              <h2 className="section-title" style={{ font: 'var(--md-sys-typescale-headline-small)' }}>
                SmartSteamEmu Linux
              </h2>
              <p className="section-hint" style={{ maxWidth: 640 }}>
                A modern launcher for the SmartSteamEmu Windows binaries. The emulator itself is
                started through Proton or Wine, every option of the original launcher is available
                here, and the configuration stays compatible with the Windows
                <code> config.xml</code>.
              </p>
            </div>
          </div>

          <div className="divider" />

          <dl className="kv">
            <dt>Emulator folder</dt>
            <dd className="mono">{state?.sseFolder || 'not found'}</dd>
            <dt>Configuration</dt>
            <dd className="mono">{state?.configPath || ''}</dd>
            <dt>Runtime</dt>
            <dd>
              {state && state.runtimes.length > 0
                ? state.runtimes.map((runtime) => (
                    <Chip key={runtime.path} tone="outline">
                      {runtime.label}
                    </Chip>
                  ))
                : 'none detected'}
            </dd>
            <dt>Steam libraries</dt>
            <dd className="mono">
              {state?.steam?.libraries.join(', ') || 'Steam was not found on this system'}
            </dd>
          </dl>
        </section>

        <section className="glass glass--flat" style={{ padding: 24 }}>
          <h2 className="section-title">How it works</h2>
          <ol className="stack" style={{ paddingLeft: 20, margin: 0, gap: 10 }}>
            <li>
              The launcher writes a <code>launcher.ini</code> with exactly the same sections and keys
              as the Windows launcher.
            </li>
            <li>
              <code>SmartSteamLoader.exe</code> (32 or 64 bit) is started through Proton or Wine with
              that file as argument.
            </li>
            <li>
              The loader injects <code>SmartSteamEmu.dll</code> into the game, so the game talks to
              the emulator instead of the Steam client.
            </li>
            <li>
              The game keeps its <code>steam_api.dll</code> – make sure it is the original, Valve
              signed file.
            </li>
          </ol>
        </section>

        <section className="glass glass--flat" style={{ padding: 24 }}>
          <h2 className="section-title">Project</h2>
          <p className="section-hint">
            The launcher is based on the decompiled sources of the SmartSteamEmu launcher
            (<code>HellCatz2000/SmartSteamEmu</code>) and re-implements its behaviour for Linux.
          </p>
          <div className="row row--wrap">
            <Button
              variant="outlined"
              small
              onClick={() =>
                void window.sse.openExternal('https://github.com/HellCatz2000/SmartSteamEmu')
              }
            >
              <ExternalIcon size={16} /> Upstream sources
            </Button>
            <Button
              variant="outlined"
              small
              onClick={() =>
                void window.sse.openExternal('https://github.com/Zukazukavic/granny-linux')
              }
            >
              <ExternalIcon size={16} /> This project
            </Button>
          </div>
          <p className="section-hint" style={{ marginTop: 16 }}>
            SmartSteamEmu is a third party project. This launcher only drives the existing binaries
            and does not modify them – make sure your use complies with the respective terms.
          </p>
        </section>
      </div>
    </div>
  )
}
