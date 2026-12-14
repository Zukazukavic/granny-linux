import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { verifySteamApi } from '../src/main/core/authenticode'

let workspace = ''

/** Builds a minimal PE file with a certificate table containing the given DER. */
function buildPeWithCertificate(certificateBytes: Buffer): Buffer {
  const dosHeader = Buffer.alloc(0x40)
  dosHeader.writeUInt16LE(0x5a4d, 0) // 'MZ'
  dosHeader.writeUInt32LE(0x40, 0x3c) // e_lfanew

  const peOffset = 0x40
  const coff = Buffer.alloc(20)
  coff.writeUInt16LE(0x014c, 0) // machine: i386
  coff.writeUInt16LE(1, 2) // number of sections

  // PE32 optional header
  const optional = Buffer.alloc(96 + 8 * 16)
  optional.writeUInt16LE(0x10b, 0) // magic PE32
  optional.writeUInt32LE(0x200, 16) // size of optional header

  const certificateOffset = dosHeader.length + 4 + coff.length + optional.length + 512
  // Data directory entry 4 = certificate table
  optional.writeUInt32LE(certificateOffset, 96 + 4 * 8)
  optional.writeUInt32LE(certificateBytes.length, 96 + 4 * 8 + 4)

  const header = Buffer.concat([dosHeader, Buffer.from('PE\0\0', 'ascii'), coff, optional])
  const file = Buffer.alloc(certificateOffset + certificateBytes.length)
  header.copy(file, 0)
  certificateBytes.copy(file, certificateOffset)
  return file
}

/** WIN_CERTIFICATE header + a PKCS#7 blob that contains a printable string. */
function buildCertificate(subject: string): Buffer {
  const der = Buffer.concat([
    Buffer.from([0x30, 0x0d, 0x06, 0x0b]), // SEQUENCE + OID placeholder
    Buffer.from([0x13, subject.length]),
    Buffer.from(subject, 'ascii')
  ])
  const header = Buffer.alloc(8)
  header.writeUInt32LE(der.length + 8, 0)
  header.writeUInt16LE(0x0200, 4) // wRevision
  header.writeUInt16LE(0x0002, 6) // wCertificateType: PKCS#7
  return Buffer.concat([header, der])
}

beforeEach(() => {
  workspace = fs.mkdtempSync(path.join(os.tmpdir(), 'sse-auth-'))
})

afterEach(() => {
  fs.rmSync(workspace, { recursive: true, force: true })
})

describe('steam_api.dll verification', () => {
  it('detects a Valve signature', () => {
    const file = path.join(workspace, 'steam_api.dll')
    fs.writeFileSync(file, buildPeWithCertificate(buildCertificate('Valve Corporation')))

    const status = verifySteamApi(file)
    expect(status.exists).toBe(true)
    expect(status.signed).toBe(true)
    expect(status.signers).toContain('Valve Corporation')
    expect(status.sha256).toHaveLength(64)
  })

  it('reports a signature from another vendor', () => {
    const file = path.join(workspace, 'steam_api.dll')
    fs.writeFileSync(file, buildPeWithCertificate(buildCertificate('Some Other Publisher')))

    const status = verifySteamApi(file)
    expect(status.exists).toBe(true)
    expect(status.signed).toBe(false)
    expect(status.signers).toContain('Some Other Publisher')
    expect(status.error).toContain('not by Valve')
  })

  it('handles a missing file', () => {
    const status = verifySteamApi(path.join(workspace, 'nope.dll'))
    expect(status.exists).toBe(false)
    expect(status.signed).toBe(false)
  })

  it('handles a file without a certificate table', () => {
    const file = path.join(workspace, 'steam_api.dll')
    fs.writeFileSync(file, Buffer.from('not a PE file at all'))

    const status = verifySteamApi(file)
    expect(status.exists).toBe(true)
    expect(status.signed).toBe(false)
    expect(status.error).toBeTruthy()
  })
})
