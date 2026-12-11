# CharaStudio Desktop

An independent, local-first character creation studio inspired by modern AI-assisted 3D character workflows. This project does **not** include Charakuru source code, assets, character kits, or proprietary content.

## Current preview
- Tauri 2 + React + TypeScript desktop shell.
- Three.js viewport with a neutral procedural placeholder mannequin.
- Import and preview `.vrm`, `.glb`, and `.gltf` files.
- VRM runtime detection through `@pixiv/three-vrm`.
- Project metadata export (`.charastudio.json`), local reference-image selection, expression presets, and AI provider configuration UI.
- No cloud account required for the local workspace.

## Windows prerequisites
1. Install Node.js 20+.
2. Install Rust stable using rustup.
3. Install Microsoft C++ Build Tools (Desktop development with C++).
4. Install the WebView2 runtime (normally present on Windows 10/11).

## Run in development
```powershell
npm install
npm run tauri dev
```

## Build Windows installer
```powershell
npm install
npm run tauri build
```
Installer output is written under `src-tauri/target/release/bundle/`.

## Roadmap / modules not yet implemented
This repository is an initial application foundation, not a claim that every advanced feature is complete:
- Character generation provider adapters (image and 3D generation).
- Rig editor: humanoid bone mapping, skin weights, rest-pose editing and validation.
- VRM expression controller and live blink/gaze control.
- Motion timeline, retargeting and animation clip library.
- Annotation canvas for reference images.
- AI agent tool loop with explicit preview/approval before applying edits.
- Secure API-key storage via Windows Credential Manager / OS keychain.
- Native project database, autosave, backup and recovery.
- VRM export pipeline and automated packaging tests.

## Security
The current preview stores provider settings in React session state only. It does not send prompts or API keys to a provider. Do not paste production secrets into this preview. Secure OS credential storage and explicit provider execution must be implemented before live AI calls are enabled.

## License
Original project scaffolding and UI code. Third-party dependencies retain their own licenses. This project is not affiliated with or endorsed by the creators of Charakuru.
