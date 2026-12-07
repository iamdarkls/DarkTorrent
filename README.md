# DarkTorrent

Experimental desktop BitTorrent client. Rust + librqbit + Tauri 2 + React/TypeScript.

## Development

Install Rust, Node 22, Python and Tauri platform prerequisites. Run:

```sh
npm install
python -m pip install Pillow
python scripts/icon.py
npm run tauri -- icon app-icon.png
npm run tauri -- dev
```

Downloads default to Downloads/DarkTorrent. Settings allow changing the folder for new torrents and global speed limits. The engine persists sessions in app data. Forget keeps files; destructive deletion requires confirmation. File selection is available after metadata arrives.

## Installers and OTA

Desktop installers workflow builds Windows NSIS/MSI, macOS DMG and Linux DEB/AppImage. Download artifacts from Actions after successful builds.

For signed OTA, run locally `npx tauri signer generate --write-keys ~/.tauri/darktorrent.key` and store the private key securely outside Git. Set repository Actions variable TAURI_SIGNING_PUBLIC_KEY to the generated public key contents, secret TAURI_SIGNING_PRIVATE_KEY to private key contents and TAURI_SIGNING_PRIVATE_KEY_PASSWORD to its password. Never commit private keys. Bump matching versions in package.json, src-tauri/Cargo.toml and src-tauri/tauri.conf.json, then push to main. The signed release workflow creates the version tag and draft, tests the engine, builds all platforms and validates the installer assets and updater manifest before publishing automatically. Published versions are skipped. A failed draft remains unpublished; retry failed jobs or manually dispatch on the same commit. OTA is disabled in unsigned development builds. OS code signing/notarization is separate and not yet configured.

The CLI prototype remains available with cargo run -- ./downloads '<magnet>'.

MIT license. Use only content you have permission to share.
