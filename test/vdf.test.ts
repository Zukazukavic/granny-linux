import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { parseVdf, vdfString } from '../src/main/core/vdf'
import { readLibraryFolders, readLibraryGames } from '../src/main/core/steam'

describe('KeyValues parser', () => {
  it('parses a nested document', () => {
    const parsed = parseVdf(`"libraryfolders"
{
  "0"
  {
    "path"  "/home/user/.steam/steam"
    "label" ""
  }
}`)

    const folders = parsed.libraryfolders as Record<string, Record<string, string>>
    expect(vdfString(folders['0'], 'path')).toBe('/home/user/.steam/steam')
  })

  it('ignores comments and unquoted tokens', () => {
    const parsed = parseVdf(`"AppState"
{
  // a comment
  "appid"  "620"
  "StateFlags"  "4"
  [$WIN32]
  "name" "Portal 2"
}`)
    const state = parsed.AppState as Record<string, string>
    expect(state.appid).toBe('620')
    expect(state.name).toBe('Portal 2')
  })

  it('parses the modern "paths" layout', () => {
    const parsed = parseVdf(`"libraryfolders"
{
  "paths"
  {
    "0" { "path" "/games/library" }
  }
}`)
    const paths = (parsed.libraryfolders as Record<string, Record<string, Record<string, string>>>).paths
    expect(paths['0'].path).toBe('/games/library')
  })
})

describe('steam discovery', () => {
  it('reads the library folders of a fake Steam installation', () => {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), 'sse-steam-'))
    fs.mkdirSync(path.join(root, 'steamapps', 'common', 'Portal 2'), { recursive: true })
    fs.writeFileSync(path.join(root, 'steamapps', 'common', 'Portal 2', 'portal2.exe'), 'MZ')
    fs.writeFileSync(path.join(root, 'steamapps', 'common', 'Portal 2', 'steam_api.dll'), 'MZ')
    fs.writeFileSync(
      path.join(root, 'steamapps', 'appmanifest_620.acf'),
      `"AppState"
{
  "appid"  "620"
  "name"  "Portal 2"
  "installdir"  "Portal 2"
}`
    )
    fs.writeFileSync(
      path.join(root, 'steamapps', 'libraryfolders.vdf'),
      `"libraryfolders"
{
  "0" { "path" "${root}" }
}`
    )

    const libraries = readLibraryFolders(root)
    expect(libraries).toContain(root)

    const games = readLibraryGames(root)
    expect(games).toHaveLength(1)
    expect(games[0].appId).toBe('620')
    expect(games[0].name).toBe('Portal 2')
    expect(games[0].exePath.endsWith('portal2.exe')).toBe(true)
    expect(games[0].hasSteamApi).toBe(true)
    expect(games[0].hasSteamApi64).toBe(false)

    fs.rmSync(root, { recursive: true, force: true })
  })
})
