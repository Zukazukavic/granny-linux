# SmartSteamEmu payload

This directory holds the **Windows** binaries of the SmartSteamEmu emulator
(`SmartSteamLoader.exe`, `SmartSteamEmu.dll`, `SmartSteamEmu64.dll`, the
overlay plugin and the avatar).

They are **not** part of this git repository – they are fetched by

```bash
npm run fetch:sse          # or: bash scripts/fetch-sse-payload.sh
```

and are baked into the AppImage by `scripts/build-appimage.sh`.

At runtime the launcher copies the payload to
`~/.local/share/sse-linux/SmartSteamEmu` because the AppImage is mounted
read-only while the loader has to write its log and the save games next to
its DLLs.

If you prefer to use your own copy, leave this directory empty and point the
launcher to your folder in *Runtime → SmartSteamEmu files*.

## Overriding the source

```bash
SSE_PAYLOAD_DIR=/path/to/SmartSteamEmu     # use an extracted tree
SSE_PAYLOAD_ARCHIVE=/path/to/release.zip  # use an archive
SSE_PAYLOAD_URL=https://example.com/x.zip # download an archive
SSE_REPO=owner/repo SSE_REF=main           # use another GitHub mirror
```
