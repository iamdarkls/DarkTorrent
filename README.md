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

Downloads are stored in the user's Downloads/DarkTorrent directory. Forget removes the task, not its files. The current prototype does not yet persist the desktop session across launches.

## Installers and OTA

Desktop installers workflow builds Windows NSIS/MSI, macOS DMG and Linux DEB/AppImage. Download artifacts from Actions after successful builds.

For signed OTA, run locally `npm run tauri -- signer generate -w ~/.tauri/darktorrent.key` and store the private key securely outside Git. Set repository Actions variable TAURI_SIGNING_PUBLIC_KEY to the generated public key contents, secret TAURI_SIGNING_PRIVATE_KEY to private key contents and TAURI_SIGNING_PRIVATE_KEY_PASSWORD to its password. Never commit private keys. Tag a matching version (e.g. v0.1.0) to build a draft signed release. Review all platform artifacts and latest.json before publishing. OTA is disabled in unsigned development builds. OS code signing/notarization is separate and not yet configured.

The CLI prototype remains available with cargo run -- ./downloads '<magnet>'.

MIT license. Use only content you have permission to share.
