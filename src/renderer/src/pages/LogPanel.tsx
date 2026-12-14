import { useEffect, useRef } from 'react'
import { useUiStore } from '../state/store'
import { Button } from '../components/ui'
import { CloseIcon, TrashIcon } from '../components/Icons'

/** Floating panel that shows the launcher output (`launcher.ini`, wine output…). */
export function LogPanel(): JSX.Element {
  const lines = useUiStore((value) => value.logLines)
  const clearLog = useUiStore((value) => value.clearLog)
  const setLogOpen = useUiStore((value) => value.setLogOpen)
  const bodyRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const element = bodyRef.current
    if (element) element.scrollTop = element.scrollHeight
  }, [lines])

  return (
    <section className="log-panel glass" aria-label="Launcher log">
      <header className="dialog__head" style={{ padding: '12px 12px 8px 16px' }}>
        <div className="dialog__title" style={{ font: 'var(--md-sys-typescale-title-medium)' }}>
          Log
        </div>
        <div className="spacer" />
        <Button variant="icon" title="Clear" onClick={clearLog}>
          <TrashIcon size={18} />
        </Button>
        <Button variant="icon" title="Hide" onClick={() => setLogOpen(false)}>
          <CloseIcon size={18} />
        </Button>
      </header>
      <div className="log-panel__body" ref={bodyRef}>
        {lines.length === 0 ? 'No output yet.' : lines.join('\n')}
      </div>
    </section>
  )
}
