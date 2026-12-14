import { describe, expect, it } from 'vitest'
import { parseConfig, serialiseConfig } from '../src/main/core/xml'
import { defaultGameEntry, defaultGlobalConfig } from '../src/main/core/defaults'
import type { GameEntry, GlobalConfig } from '../src/shared/types'

/** The `config.xml` shipped with SmartSteamEmu 1.4.3 (real world sample). */
const SAMPLE = `<?xml version="1.0" encoding="utf-8"?>
<Config xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <MasterServerAddress>
    <string>188.40.40.201:27010</string>
  </MasterServerAddress>
  <BroadcastAddress>
    <string>255.255.255.255</string>
  </BroadcastAddress>
  <BanList />
  <SortBy>SortByName</SortBy>
  <GroupBy>GroupByNone</GroupBy>
  <WindowSizeX>339</WindowSizeX>
  <WindowSizeY>453</WindowSizeY>
  <WindowPosX>26</WindowPosX>
  <WindowPosY>26</WindowPosY>
  <HideMissingShortcut>false</HideMissingShortcut>
  <HideToTray>false</HideToTray>
  <ParanoidMode>false</ParanoidMode>
  <AvatarPath>avatar.png</AvatarPath>
  <PersonaName>AccountName</PersonaName>
  <SteamIdGeneration>Static</SteamIdGeneration>
  <ManualSteamId>0</ManualSteamId>
  <Language>English</Language>
  <LowViolence>false</LowViolence>
  <StorageOnAppdata>true</StorageOnAppdata>
  <SeparateStorageByName>false</SeparateStorageByName>
  <AutomaticallyJoinInvite>true</AutomaticallyJoinInvite>
  <EnableHTTP>false</EnableHTTP>
  <EnableInGameVoice>false</EnableInGameVoice>
  <EnableLobbyFilter>true</EnableLobbyFilter>
  <DisableFriendList>false</DisableFriendList>
  <DisableLeaderboard>false</DisableLeaderboard>
  <SecuredServer>true</SecuredServer>
  <EnableVR>false</EnableVR>
  <Offline>false</Offline>
  <QuickJoinHotkey>SHIFT + TAB</QuickJoinHotkey>
  <EnableLog>false</EnableLog>
  <MarkLogHotkey>CTRL + ALT + M</MarkLogHotkey>
  <LogFilter>User Logged On</LogFilter>
  <Minidump>true</Minidump>
  <ListenPort>31313</ListenPort>
  <MaximumPort>10</MaximumPort>
  <DiscoveryInterval>3</DiscoveryInterval>
  <MaximumConnection>200</MaximumConnection>
  <AllowAnyoneConnect>true</AllowAnyoneConnect>
  <AdminPass />
  <EnableOverlay>true</EnableOverlay>
  <EnableOnlinePlay>true</EnableOnlinePlay>
  <OverlayLanguage />
  <OverlayScreenshotHotkey>F12</OverlayScreenshotHotkey>
</Config>`

function makeGame(overrides: Partial<GameEntry> = {}): GameEntry {
  return { ...defaultGameEntry(), ...overrides }
}

describe('config.xml', () => {
  it('reads the configuration written by the Windows launcher', () => {
    const config = parseConfig(SAMPLE)

    expect(config.MasterServerAddress).toEqual(['188.40.40.201:27010'])
    expect(config.BroadcastAddress).toEqual(['255.255.255.255'])
    expect(config.BanList).toEqual([])
    expect(config.SortBy).toBe('SortByName')
    expect(config.GroupBy).toBe('GroupByNone')
    expect(config.WindowSizeX).toBe(339)
    expect(config.HideMissingShortcut).toBe(false)
    expect(config.AvatarPath).toBe('avatar.png')
    expect(config.PersonaName).toBe('AccountName')
    expect(config.SteamIdGeneration).toBe('Static')
    expect(config.ManualSteamId).toBe(0)
    expect(config.Language).toBe('English')
    expect(config.LowViolence).toBe(false)
    expect(config.StorageOnAppdata).toBe(true)
    expect(config.AutomaticallyJoinInvite).toBe(true)
    expect(config.EnableLobbyFilter).toBe(true)
    expect(config.SecuredServer).toBe(true)
    expect(config.QuickJoinHotkey).toBe('SHIFT + TAB')
    expect(config.MarkLogHotkey).toBe('CTRL + ALT + M')
    expect(config.LogFilter).toBe('User Logged On')
    expect(config.Minidump).toBe(true)
    expect(config.ListenPort).toBe(31313)
    expect(config.MaximumPort).toBe(10)
    expect(config.DiscoveryInterval).toBe(3)
    expect(config.MaximumConnection).toBe(200)
    expect(config.AllowAnyoneConnect).toBe(true)
    expect(config.AdminPass).toBe('')
    expect(config.EnableOverlay).toBe(true)
    expect(config.EnableOnlinePlay).toBe(true)
    expect(config.OverlayLanguage).toBe('')
    expect(config.OverlayScreenshotHotkey).toBe('F12')
    // Fields that only exist in newer releases fall back to the defaults.
    expect(config.CleanLog).toBe(true)
    expect(config.OnlineKey).toBe('')
  })

  it('writes the same header and element order as the Windows launcher', () => {
    const xml = serialiseConfig(parseConfig(SAMPLE))
    const lines = xml.split('\r\n')

    expect(lines[0]).toBe('<?xml version="1.0" encoding="utf-8"?>')
    expect(lines[1]).toBe(
      '<Config xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">'
    )
    expect(lines[2]).toBe('  <MasterServerAddress>')
    expect(lines[3]).toBe('    <string>188.40.40.201:27010</string>')
    expect(lines[4]).toBe('  </MasterServerAddress>')
    expect(lines[5]).toBe('  <BroadcastAddress>')
    expect(lines[7]).toBe('  </BroadcastAddress>')
    expect(lines[8]).toBe('  <BanList />')
    expect(lines[lines.length - 1]).toBe('</Config>')
  })

  it('round trips a configuration with games', () => {
    const config: GlobalConfig = {
      ...defaultGlobalConfig(),
      m_Apps: [
        makeGame({
          GameName: 'Portal 2',
          AppId: 620,
          Path: '/games/portal2/portal2.exe',
          Category: 'Shooter',
          Persist: true,
          Use64Launcher: true,
          LowViolence: 1,
          EnableHTTP: 0,
          DlcList: [{ DlcId: 'src123', DlcName: 'Test DLC', Disabled: false }],
          DirectPatchList: ['mymodule.dll=12ab;74fe;ebfe'],
          BroadcastAddress: ['10.0.0.1']
        })
      ]
    }

    const xml = serialiseConfig(config)
    const parsed = parseConfig(xml)

    expect(parsed.m_Apps).toHaveLength(1)
    const game = parsed.m_Apps[0]
    expect(game.GameName).toBe('Portal 2')
    expect(game.AppId).toBe(620)
    expect(game.Path).toBe('/games/portal2/portal2.exe')
    expect(game.Persist).toBe(true)
    expect(game.Use64Launcher).toBe(true)
    expect(game.LowViolence).toBe(1)
    expect(game.EnableHTTP).toBe(0)
    expect(game.DlcList).toEqual([{ DlcId: 'src123', DlcName: 'Test DLC', Disabled: false }])
    expect(game.DirectPatchList).toEqual(['mymodule.dll=12ab;74fe;ebfe'])
    expect(game.BroadcastAddress).toEqual(['10.0.0.1'])
  })

  it('writes games as repeating AppList elements (XmlElement on a collection)', () => {
    const config: GlobalConfig = {
      ...defaultGlobalConfig(),
      m_Apps: [makeGame({ GameName: 'A', AppId: 1 }), makeGame({ GameName: 'B', AppId: 2 })]
    }

    const xml = serialiseConfig(config)
    expect(xml.match(/<AppList>/g)).toHaveLength(2)
    expect(xml).toContain('    <GameName>A</GameName>')
    expect(xml).toContain('    <GameName>B</GameName>')
  })

  it('writes DLC entries as Dlc elements', () => {
    const config: GlobalConfig = {
      ...defaultGlobalConfig(),
      m_Apps: [
        makeGame({
          DlcList: [{ DlcId: 'src1', DlcName: 'Name', Disabled: true }]
        })
      ]
    }

    const xml = serialiseConfig(config)
    expect(xml).toContain('<DlcList>')
    expect(xml).toContain('<Dlc>')
    expect(xml).toContain('<DlcId>src1</DlcId>')
    expect(xml).toContain('<DlcName>Name</DlcName>')
    expect(xml).toContain('<Disabled>true</Disabled>')
  })

  it('escapes special characters', () => {
    const config: GlobalConfig = {
      ...defaultGlobalConfig(),
      PersonaName: 'A & B <tag>',
      AdminPass: '"quoted"'
    }

    const xml = serialiseConfig(config)
    expect(xml).toContain('<PersonaName>A &amp; B &lt;tag&gt;</PersonaName>')
    expect(xml).toContain('<AdminPass>"quoted"</AdminPass>')
    expect(parseConfig(xml).PersonaName).toBe('A & B <tag>')
  })

  it('survives a malformed document', () => {
    const config = parseConfig('<Config><broken>')
    expect(config.MasterServerAddress).toEqual(['188.40.40.201:27010'])
    expect(config.m_Apps).toEqual([])
  })
})
