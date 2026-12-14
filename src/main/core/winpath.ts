import path from 'node:path'

/**
 * Translation between Linux paths and the paths the Windows SmartSteamEmu
 * loader sees.
 *
 * Wine and Proton map `Z:` to the Linux filesystem root, therefore every
 * absolute Linux path can be expressed as `Z:\...`.  Paths that live inside a
 * Proton prefix (`.../compatdata/<appid>/pfx/drive_c`) are mapped to `C:\...`
 * instead, which is what the emulated Windows applications expect.
 */

const WINDOWS_PATH_RE = /^[A-Za-z]:[\\/]/
const UNC_PATH_RE = /^\\\\/

export function isWindowsPath(value: string): boolean {
  return WINDOWS_PATH_RE.test(value) || UNC_PATH_RE.test(value)
}

/** Converts `/home/user/game.exe` into `Z:\home\user\game.exe`. */
export function linuxToWindowsPath(linuxPath: string): string {
  if (!linuxPath) return ''
  if (isWindowsPath(linuxPath)) return linuxPath
  const normalised = linuxPath.split('/').join(String.fromCharCode(92))
  if (normalised.startsWith(String.fromCharCode(92))) return `Z:${normalised}`
  return `Z:${String.fromCharCode(92)}${normalised}`
}

/** Converts `Z:\home\user` into `/home/user`. */
export function windowsToLinuxPath(windowsPath: string): string {
  if (!windowsPath) return ''
  if (isWindowsPath(windowsPath)) {
    const withoutRoot = windowsPath.replace(/^[A-Za-z]:[\\/]/, '')
    return `/${withoutRoot.replace(/\\/g, '/')}`
  }
  return windowsPath
}

/**
 * Maps paths in both directions while keeping track of a Windows drive that is
 * backed by a Linux directory (the `drive_c` of a Proton prefix).
 */
export class PathMapper {
  /** Linux directory that is exposed as `C:` (e.g. `<compat>/pfx/drive_c`). */
  private readonly driveRoot: string | null

  constructor(driveRoot?: string | null) {
    this.driveRoot = driveRoot ? path.resolve(driveRoot) : null
  }

  toWindows(linuxPath: string): string {
    if (!linuxPath) return ''
    if (isWindowsPath(linuxPath)) return linuxPath

    const resolved = path.resolve(linuxPath)
    if (this.driveRoot) {
      const relative = path.relative(this.driveRoot, resolved)
      if (relative && !relative.startsWith('..') && !path.isAbsolute(relative)) {
        return `C:\\${relative.replace(/\//g, '\\')}`
      }
      if (relative === '') return 'C:\\'
    }
    return linuxToWindowsPath(resolved)
  }

  toLinux(windowsPath: string): string {
    if (!windowsPath) return ''
    if (!isWindowsPath(windowsPath)) return windowsPath

    const match = /^([A-Za-z]):[\\/](.*)$/.exec(windowsPath)
    if (!match) return windowsToLinuxPath(windowsPath)
    const drive = match[1].toUpperCase()
    const rest = match[2].replace(/\\/g, '/')

    if (drive === 'C' && this.driveRoot) {
      return path.join(this.driveRoot, rest)
    }
    return `/${rest}`
  }
}
