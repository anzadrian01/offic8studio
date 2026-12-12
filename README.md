# OFFIC8 Studio

**OFFIC8 Studio** is a local-first desktop workspace for 3D character creation, AI-assisted image-to-3D generation, mesh inspection, Blender export, and Mixamo preparation.

Built with React, TypeScript, Three.js, and Tauri 2.

## Features

- Interactive Three.js character viewport.
- Import VRM, GLB, glTF, FBX, and OBJ.
- Character pose, expressions, motion previews, and material controls.
- Local image-to-3D through Modelado where installed.
- Local Modly integration for installed generation models, including Hunyuan3D 2 Mini.
- Modly launch and connection detection, including discovery of its dynamically assigned API port from the Windows user profile.
- Blender integration for GLB-to-FBX conversion.
- Mixamo preparation guidance and export workflow.
- Local project settings and workspace.
- Optional Tencent cloud generation remains separate and is not required for local generation.

## Modly engine

OFFIC8 Studio connects to the locally installed Modly desktop app through its loopback API. It can launch the standard Windows installation at `C:\Program Files\Modly\Modly.exe`, a colocated `engines\modly\Modly.exe`, or a path provided in `OFFIC8_MODLY_EXE`.

Modly writes its active API port to `%APPDATA%\Modly\api-port`; OFFIC8 Studio reads that file rather than assuming port 8765. Generation runs locally on the machine.

**Modly is currently a separately installed engine, not bundled into the OFFIC8 Studio installer.** Its runtime, Python environments, extensions, and model weights have their own dependencies and licensing. The installer does not silently duplicate existing Hunyuan3D downloads. This separation keeps the OFFIC8 Studio installer manageable and avoids breaking an existing Modly setup. A later portable-engine package can include a supported Modly distribution and a user-selected model store after redistribution and runtime testing.

For the Hunyuan3D 2 Mini extension, the model ID is `hunyuan3d-mini`. The app defaults to this ID; choose another ID if using a different installed model.

## Windows installer

Every push to `main` and manual workflow dispatch builds Windows NSIS (`.exe`) and MSI (`.msi`) installers, plus a portable app-only ZIP, through GitHub Actions. The portable ZIP does not contain Modly, Blender, Python runtimes, or AI model weights.

1. Open the repository's **Actions** tab.
2. Select **OFFIC8 Studio Windows Installer**.
3. Open the completed run.
4. Download **OFFIC8-Studio-Windows-Installers** from Artifacts.

The first CI build is an unsigned development installer. Windows SmartScreen may show an unknown-publisher warning. Code signing can be added later using an organization-owned certificate and protected GitHub secrets.

## Build locally

Requirements: Node.js 20+, Rust stable/MSVC, Microsoft C++ Build Tools, and WebView2 Runtime.

```powershell
npm install
npm run tauri dev
npm run tauri build -- --bundles nsis,msi
```

Installer files are written under `src-tauri/target/release/bundle/`.

## Mixamo workflow

1. Use one full-body front-facing reference in a neutral A-pose or T-pose.
2. Generate a mesh using an installed local model.
3. Inspect the mesh for fused or missing limbs, holes, and detached fragments.
4. Export FBX using Blender.
5. Upload the FBX to Mixamo Auto-Rigger.

Image-to-3D output is an unrigged mesh. FBX conversion does not create a skeleton or skin weights; Mixamo performs auto-rigging. A single image cannot reveal hidden sides, so generated geometry must be inspected.

See [docs/MIXAMO-PIPELINE.md](docs/MIXAMO-PIPELINE.md).

## Local data and privacy

Reference images sent to Modly are sent only to the Modly service on the same PC. OFFIC8 Studio's Modly bridge uses loopback HTTP. Optional cloud generation is a separate feature and should be used only when the user chooses it.

Do not commit API keys, Hugging Face tokens, model weights, generated character files, or private project data.
