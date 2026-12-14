import type { SVGProps } from 'react'

/** Minimal icon set drawn with the Material Symbols style (2px stroke). */
export type IconProps = SVGProps<SVGSVGElement> & { size?: number }

function Icon({ size = 20, children, ...props }: IconProps): JSX.Element {
  return (
    <svg
      className={`icon${size <= 16 ? ' icon--sm' : size >= 24 ? ' icon--lg' : ''}`}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      aria-hidden="true"
      {...props}
    >
      {children}
    </svg>
  )
}

export const PlayIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M8 5.5v13l11-6.5-11-6.5Z" fill="currentColor" stroke="none" />
  </Icon>
)

export const LibraryIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <rect x="3" y="4" width="7" height="16" rx="1.5" />
    <rect x="13" y="4" width="8" height="7" rx="1.5" />
    <rect x="13" y="14" width="8" height="6" rx="1.5" />
  </Icon>
)

export const SettingsIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <circle cx="12" cy="12" r="3" />
    <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.2 5.2l2.1 2.1M16.7 16.7l2.1 2.1M18.8 5.2l-2.1 2.1M7.3 16.7l-2.1 2.1" />
  </Icon>
)

export const RocketIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M13.5 3.5c3.5-1.5 7-1 7-1s.5 3.5-1 7c-1.2 2.8-3.4 5-5.6 6.6l-3.5-3.5C12 9.4 13 5.9 13.5 3.5Z" />
    <circle cx="15.5" cy="8.5" r="1.6" />
    <path d="M10.4 12.6 6 14l-1.5 3.5L8 17l1.4-4.4M12 16l-1.5 4L14 18.5l1.4-4.9" />
  </Icon>
)

export const FolderIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M3 7.5A1.5 1.5 0 0 1 4.5 6h4.2l2 2.4h8.8A1.5 1.5 0 0 1 21 9.9v8.6a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5Z" />
  </Icon>
)

export const TrashIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M4 7h16M9.5 7V5.2A1.2 1.2 0 0 1 10.7 4h2.6a1.2 1.2 0 0 1 1.2 1.2V7M6.5 7l.9 12.1A1.5 1.5 0 0 0 8.9 20.5h6.2a1.5 1.5 0 0 0 1.5-1.4L17.5 7" />
  </Icon>
)

export const EditIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M4 20.5h4L19 9.5a2.1 2.1 0 0 0-3-3L5 17.5Z" />
    <path d="M14.5 6.5l3 3" />
  </Icon>
)

export const SearchIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <circle cx="11" cy="11" r="6.5" />
    <path d="M16 16l4.5 4.5" />
  </Icon>
)

export const PlusIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M12 5v14M5 12h14" />
  </Icon>
)

export const CloseIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M6 6l12 12M18 6L6 18" />
  </Icon>
)

export const CheckIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M4.5 12.5l5 5 10-11" />
  </Icon>
)

export const InfoIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <circle cx="12" cy="12" r="9" />
    <path d="M12 11v5.5M12 7.6v.6" />
  </Icon>
)

export const WarningIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M12 3.8 21.2 20H2.8Z" />
    <path d="M12 9.5v4.2M12 16.6v.5" />
  </Icon>
)

export const TerminalIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <rect x="3" y="4.5" width="18" height="15" rx="2" />
    <path d="M7.5 10l2.5 2.5L7.5 15M12.5 15.5h4" />
  </Icon>
)

export const RefreshIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M20 12a8 8 0 1 1-2.6-5.9" />
    <path d="M20 4v4.5h-4.5" />
  </Icon>
)

export const ExternalIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M14 4h6v6M20 4l-8.5 8.5" />
    <path d="M18 14v4.5A1.5 1.5 0 0 1 16.5 20h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10" />
  </Icon>
)

export const SteamIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <circle cx="16.5" cy="7.5" r="3.5" />
    <circle cx="7" cy="13" r="3.5" />
    <circle cx="13" cy="17" r="3.5" />
    <path d="M10 14.5 14.5 10M8.6 10.4 5 11.6M15.2 14.2l-.8 3.6" />
  </Icon>
)

export const LayersIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M12 3.5 21 8l-9 4.5L3 8Z" />
    <path d="M3 12.5 12 17l9-4.5M3 16.5 12 21l9-4.5" />
  </Icon>
)

export const PaletteIcon = (props: IconProps): JSX.Element => (
  <Icon {...props}>
    <path d="M12 3.5a8.5 8.5 0 1 0 0 17c1.2 0 1.8-.8 1.8-1.7 0-.5-.2-.9-.5-1.2-.3-.3-.5-.7-.5-1.2 0-.9.8-1.7 1.7-1.7h1.4a4.6 4.6 0 0 0 4.6-4.6c0-3.8-3.7-6.6-8.5-6.6Z" />
    <circle cx="7.5" cy="11.5" r="1.2" fill="currentColor" />
    <circle cx="10.5" cy="7.5" r="1.2" fill="currentColor" />
    <circle cx="15" cy="8" r="1.2" fill="currentColor" />
  </Icon>
)
