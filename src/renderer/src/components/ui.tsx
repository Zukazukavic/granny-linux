import {
  useEffect,
  useId,
  useRef,
  type ChangeEvent,
  type ReactNode
} from 'react'
import { CheckIcon, CloseIcon } from './Icons'

/* ------------------------------------------------------------------ button */

type ButtonVariant = 'filled' | 'tonal' | 'outlined' | 'text' | 'danger' | 'icon'

export interface ButtonProps {
  children?: ReactNode
  variant?: ButtonVariant
  small?: boolean
  disabled?: boolean
  title?: string
  onClick?: () => void
  type?: 'button' | 'submit'
}

export function Button({
  children,
  variant = 'text',
  small,
  disabled,
  title,
  onClick,
  type = 'button'
}: ButtonProps): JSX.Element {
  const classes = ['btn', `btn--${variant}`]
  if (small) classes.push('btn--small')
  return (
    <button className={classes.join(' ')} disabled={disabled} title={title} onClick={onClick} type={type}>
      {children}
    </button>
  )
}

/* ------------------------------------------------------------------ switch */

export interface SwitchProps {
  checked: boolean
  disabled?: boolean
  onChange: (checked: boolean) => void
  label?: string
}

export function Switch({ checked, disabled, onChange, label }: SwitchProps): JSX.Element {
  return (
    <label className={`switch${disabled ? ' switch--disabled' : ''}`} title={label}>
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event: ChangeEvent<HTMLInputElement>) => onChange(event.target.checked)}
      />
      <span className="switch__track" />
      <span className="switch__thumb" />
    </label>
  )
}

/* ------------------------------------------------------- tri-state switch */

export interface TriStateProps {
  /** -1 inherit, 0 off, 1 on */
  value: number
  disabled?: boolean
  onChange: (value: number) => void
}

/** Mirrors the "&lt;Use Global Setting&gt;" dropdown of the Windows launcher. */
export function TriStateSwitch({ value, disabled, onChange }: TriStateProps): JSX.Element {
  return (
    <span className="tristate">
      <button
        type="button"
        className="tristate__badge"
        data-active={value === -1}
        disabled={disabled}
        title="Use the global setting"
        onClick={() => onChange(value === -1 ? 1 : -1)}
      >
        {value === -1 ? 'Auto' : ''}
      </button>
      <Switch
        checked={value === 1}
        disabled={disabled}
        onChange={(checked) => onChange(checked ? 1 : 0)}
      />
    </span>
  )
}

/* ---------------------------------------------------------------- checkbox */

export interface CheckboxProps {
  checked: boolean
  disabled?: boolean
  label: string
  onChange: (checked: boolean) => void
}

export function Checkbox({ checked, disabled, label, onChange }: CheckboxProps): JSX.Element {
  return (
    <label className="checkbox">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event: ChangeEvent<HTMLInputElement>) => onChange(event.target.checked)}
      />
      <span className="checkbox__box">
        <CheckIcon className="checkbox__check" size={12} />
      </span>
      <span>{label}</span>
    </label>
  )
}

/* -------------------------------------------------------------- text field */

export interface TextFieldProps {
  label?: string
  value: string
  placeholder?: string
  disabled?: boolean
  mono?: boolean
  multiline?: boolean
  rows?: number
  onChange: (value: string) => void
}

export function TextField({
  label,
  value,
  placeholder,
  disabled,
  mono,
  multiline,
  rows = 6,
  onChange
}: TextFieldProps): JSX.Element {
  const id = useId()
  return (
    <div className={`field${multiline ? ' field--multiline' : ''}`}>
      {label ? (
        <label className="field__label" htmlFor={id}>
          {label}
        </label>
      ) : null}
      <div className="field__control">
        {multiline ? (
          <textarea
            id={id}
            value={value}
            rows={rows}
            disabled={disabled}
            placeholder={placeholder}
            spellCheck={false}
            style={mono ? { fontFamily: 'var(--md-ref-typeface-mono)', fontSize: 12 } : undefined}
            onChange={(event) => onChange(event.target.value)}
          />
        ) : (
          <input
            id={id}
            type="text"
            value={value}
            disabled={disabled}
            placeholder={placeholder}
            spellCheck={false}
            style={mono ? { fontFamily: 'var(--md-ref-typeface-mono)', fontSize: 12 } : undefined}
            onChange={(event) => onChange(event.target.value)}
          />
        )}
      </div>
    </div>
  )
}

/* ------------------------------------------------------------------ select */

export interface SelectOption {
  value: string
  label: string
}

export interface SelectProps {
  label?: string
  value: string
  options: SelectOption[]
  disabled?: boolean
  onChange: (value: string) => void
}

export function Select({ label, value, options, disabled, onChange }: SelectProps): JSX.Element {
  const id = useId()
  return (
    <div className="field">
      {label ? (
        <label className="field__label" htmlFor={id}>
          {label}
        </label>
      ) : null}
      <div className="field__control">
        <select
          id={id}
          value={value}
          disabled={disabled}
          onChange={(event) => onChange(event.target.value)}
        >
          {options.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </div>
    </div>
  )
}

/* -------------------------------------------------------------------- tabs */

export interface TabItem {
  id: string
  label: string
}

export interface TabsProps {
  items: TabItem[]
  active: string
  onChange: (id: string) => void
}

export function Tabs({ items, active, onChange }: TabsProps): JSX.Element {
  return (
    <div className="tabs" role="tablist">
      {items.map((item) => (
        <button
          key={item.id}
          role="tab"
          type="button"
          className="tab"
          aria-selected={item.id === active}
          onClick={() => onChange(item.id)}
        >
          {item.label}
        </button>
      ))}
    </div>
  )
}

/* ------------------------------------------------------------------ dialog */

export interface DialogProps {
  open: boolean
  title: string
  onClose: () => void
  children: ReactNode
  footer?: ReactNode
  width?: number
}

export function Dialog({ open, title, onClose, children, footer, width }: DialogProps): JSX.Element | null {
  const ref = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) return
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') onClose()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [open, onClose])

  if (!open) return null

  return (
    <div
      className="dialog-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose()
      }}
    >
      <div
        className="dialog glass"
        ref={ref}
        role="dialog"
        aria-modal="true"
        style={width ? { width: `min(${width}px, 100%)` } : undefined}
      >
        <div className="dialog__head">
          <div className="dialog__title">{title}</div>
          <div className="spacer" />
          <Button variant="icon" onClick={onClose} title="Close">
            <CloseIcon />
          </Button>
        </div>
        <div className="dialog__body">{children}</div>
        {footer ? <div className="dialog__foot">{footer}</div> : null}
      </div>
    </div>
  )
}

/* --------------------------------------------------------------- snackbar */

export interface SnackbarProps {
  message: string
  error?: boolean
  onDismiss: () => void
}

export function Snackbar({ message, error, onDismiss }: SnackbarProps): JSX.Element | null {
  useEffect(() => {
    if (!message) return
    const timer = window.setTimeout(onDismiss, error ? 7000 : 4000)
    return () => window.clearTimeout(timer)
  }, [message, error, onDismiss])

  if (!message) return null
  return (
    <div className={`snackbar${error ? ' snackbar--error' : ''}`} role="status">
      <span>{message}</span>
    </div>
  )
}

/* -------------------------------------------------------------------- chip */

export function Chip({
  children,
  tone = 'default'
}: {
  children: ReactNode
  tone?: 'default' | 'outline' | 'ok' | 'warn' | 'error'
}): JSX.Element {
  const classes = ['chip']
  if (tone !== 'default') classes.push(`chip--${tone}`)
  return <span className={classes.join(' ')}>{children}</span>
}

/* ------------------------------------------------------------------ slider */

export function Slider({
  value,
  min,
  max,
  step = 1,
  disabled,
  onChange
}: {
  value: number
  min: number
  max: number
  step?: number
  disabled?: boolean
  onChange: (value: number) => void
}): JSX.Element {
  return (
    <input
      className="slider"
      type="range"
      value={value}
      min={min}
      max={max}
      step={step}
      disabled={disabled}
      onChange={(event) => onChange(Number(event.target.value))}
    />
  )
}

/* ------------------------------------------------------------------- misc */

export function SettingRow({
  title,
  description,
  children
}: {
  title: string
  description?: string
  children: ReactNode
}): JSX.Element {
  return (
    <div className="list-item">
      <div className="list-item__text">
        <div className="list-item__title">{title}</div>
        {description ? <div className="list-item__support">{description}</div> : null}
      </div>
      {children}
    </div>
  )
}
