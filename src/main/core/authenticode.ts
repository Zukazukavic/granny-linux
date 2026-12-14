import crypto from 'node:crypto'
import fs from 'node:fs'
import type { SteamApiStatus } from '@shared/types'

/**
 * Verification of the game's `steam_api.dll`.
 *
 * SmartSteamEmu hooks the original Valve `steam_api.dll`; a modified (for
 * example "pre-cracked") DLL will not work.  The Windows launcher validates the
 * Authenticode signature, which cannot be done with Win32 APIs on Linux, so
 * the PE certificate table is inspected directly: the signer is looked up in
 * the embedded PKCS#7 blob.
 */

function readUInt16LE(buffer: Buffer, offset: number): number {
  return buffer.readUInt16LE(offset)
}

function readUInt32LE(buffer: Buffer, offset: number): number {
  return buffer.readUInt32LE(offset)
}

/** Returns the file offset and size of the PE certificate table. */
function findCertificateTable(buffer: Buffer): { offset: number; size: number } | null {
  if (buffer.length < 0x40) return null
  if (buffer.readUInt16LE(0) !== 0x5a4d) return null // 'MZ'

  const peOffset = readUInt32LE(buffer, 0x3c)
  if (peOffset + 24 > buffer.length) return null
  if (buffer.readUInt32LE(peOffset) !== 0x00004550) return null // 'PE\0\0'

  const optionalHeaderOffset = peOffset + 24
  const magic = readUInt16LE(buffer, optionalHeaderOffset)
  let dataDirectoryOffset: number
  if (magic === 0x10b) dataDirectoryOffset = optionalHeaderOffset + 96
  else if (magic === 0x20b) dataDirectoryOffset = optionalHeaderOffset + 112
  else return null

  const certificateEntry = dataDirectoryOffset + 4 * 8
  if (certificateEntry + 8 > buffer.length) return null

  const offset = readUInt32LE(buffer, certificateEntry)
  const size = readUInt32LE(buffer, certificateEntry + 4)
  if (!offset || !size) return null
  return { offset, size }
}

/** Extracts the readable strings of the DER encoded PKCS#7 blob. */
function extractDerStrings(der: Buffer): string[] {
  const strings: string[] = []
  const stringTags = new Set([0x0c, 0x13, 0x16, 0x1a, 0x1e])

  for (let index = 0; index < der.length - 2; index++) {
    const tag = der[index]
    if (!stringTags.has(tag)) continue
    const length = der[index + 1]
    if (length & 0x80) continue // long form – rare for certificate names
    if (length === 0 || length > 0x80) continue
    const start = index + 2
    const end = start + length
    if (end > der.length) continue

    let value = ''
    let printable = true
    for (let cursor = start; cursor < end; cursor++) {
      const code = der[cursor]
      if (code < 0x20 || code > 0x7e) {
        printable = false
        break
      }
      value += String.fromCharCode(code)
    }
    if (printable && value.trim().length > 0) strings.push(value.trim())
  }

  return strings
}

/** Checks whether the file carries a Valve signature. */
export function verifySteamApi(filePath: string): SteamApiStatus {
  const status: SteamApiStatus = {
    path: filePath,
    exists: false,
    signed: false,
    signers: [],
    sha256: '',
    size: 0
  }

  let buffer: Buffer
  try {
    buffer = fs.readFileSync(filePath)
  } catch {
    return status
  }

  status.exists = true
  status.size = buffer.length
  status.sha256 = crypto.createHash('sha256').update(buffer).digest('hex')

  try {
    const table = findCertificateTable(buffer)
    if (!table) {
      status.error = 'No Authenticode signature found'
      return status
    }

    const end = Math.min(table.offset + table.size, buffer.length)
    const certificate = buffer.subarray(table.offset, end)
    if (certificate.length < 8) {
      status.error = 'Malformed certificate table'
      return status
    }

    // WIN_CERTIFICATE: dwLength(4) wRevision(2) wCertificateType(2) bCertificate(...)
    const certificateType = readUInt16LE(certificate, 6)
    if (certificateType !== 0x0002) {
      status.error = 'Unsupported certificate type'
      return status
    }

    const der = certificate.subarray(8)
    const signers = extractDerStrings(der)
    status.signers = [...new Set(signers)].filter((entry) => entry.length > 3)
    status.signed = signers.some((entry) => /valve/i.test(entry))
    if (!status.signed) {
      status.error = status.signers.length
        ? 'File is signed, but not by Valve'
        : 'No signer information found'
    }
  } catch (error) {
    status.error = error instanceof Error ? error.message : String(error)
  }

  return status
}
