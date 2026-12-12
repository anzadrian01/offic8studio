# CharaStudio Desktop

**CharaStudio** is an independent, local-first 3D character workspace built with React, TypeScript, Three.js, and Tauri 2.

**Brand:** Jhaim’s Cafe & Business Solutions  
**Technology & development:** OFFIC8

## Current workspace capabilities

- Interactive Three.js viewport with orbit, zoom, framing, configurable background, and floor grid.
- Import VRM, GLB, glTF, FBX, and OBJ assets.
- Drag and drop supported 3D files into the viewport.
- VRM expression presets, expression intensity, and automatic blinking where the VRM provides compatible expressions.
- Procedural idle, walk, run, wave, talk, and turn previews; generic imported rigs receive basic node-name-based motion where matching bones exist.
- Import animation clips from GLB, glTF, and FBX; play, pause, loop, change speed, and scrub the timeline.
- Export the current scene as standard GLB or OBJ.
- Export GLB with available animation clips when supported by the source asset.
- Rig pose controls for detected humanoid bones or skeleton nodes.
- Per-mesh material targeting with tint, roughness, and metalness adjustments.
- Reference image preview.
- AI text assistant using configured OpenAI-compatible, Anthropic, Gemini, or Ollama endpoints. It provides guidance and does not directly edit the model.
- PNG viewport screenshot.
- Undo history for supported character settings.
- Local automatic recovery and `.charastudio.json` project settings backup/restore.
- Local-first operation; cloud services are not required for the 3D viewport.

## Important limitations

- This is an active development build. Features should be tested against real models and animation assets.
- Animation clips work best when track names and skeleton hierarchy match the loaded character. Automatic retargeting is not implemented.
- FBX import uses Three.js FBXLoader. FBX export requires a future Blender integration.
- OBJ does not preserve skeletons, animation, or all material/texture data.
- Standard GLB export does not preserve VRM-specific metadata; it is not a VRM export.
- Pose controls rotate existing bones; they do not create a skeleton, skin weights, or rigging.
- Material editing is limited to supported material properties.
- Project backups contain settings and edit state, not the source model binary. Keep the original model file and re-import it when restoring a project elsewhere.
- Reference image markup, direct image-to-model editing, and AI mesh generation are not implemented.
- API calls are made directly from the frontend in this development build. Browser CORS, provider policy, and key handling may limit use. Do not use production secrets in an untrusted build. Secure OS keychain storage and a native provider proxy are future hardening tasks.
- Blender path setting is a placeholder until native conversion integration is completed.

## Windows prerequisites

1. Node.js 20 or later.
2. Rust stable via rustup.
3. Microsoft C++ Build Tools (Desktop development with C++).
4. WebView2 runtime.

## Development

```powershell
npm install
npm run tauri dev
```

## Frontend build

```powershell
npm run build
```

## Windows installer

```powershell
npm install
npm run tauri build
```

Installer output is written under `src-tauri/target/release/bundle/`.

## Project safety

This repository is an independent implementation. It does not include Charakuru source code, proprietary assets, character kits, or third-party copyrighted content. Third-party dependencies retain their own licenses.
