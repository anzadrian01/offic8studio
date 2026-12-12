use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}, process::Command, time::{SystemTime, UNIX_EPOCH}};
use tauri::command;

#[derive(Serialize)]
pub struct BlenderStatus { installed: bool, path: Option<String> }

fn find_blender(requested: Option<String>) -> Result<PathBuf, String> {
    if let Some(p) = requested.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        let path = PathBuf::from(&p);
        if path.is_file() { return Ok(path); }
        return Err(format!("Blender was not found at: {}. Check Settings → External tools → Blender executable path.", p));
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            for name in if cfg!(windows) { vec!["blender.exe", "blender"] } else { vec!["blender"] } {
                let candidate = dir.join(name);
                if candidate.is_file() { return Ok(candidate); }
            }
        }
    }
    #[cfg(windows)]
    {
        for root in [std::env::var_os("ProgramFiles"), std::env::var_os("ProgramW6432")] {
            if let Some(root) = root {
                let base = PathBuf::from(root).join("Blender Foundation");
                if let Ok(entries) = fs::read_dir(base) {
                    for entry in entries.flatten() {
                        let candidate = entry.path().join("blender.exe");
                        if candidate.is_file() { return Ok(candidate); }
                    }
                }
            }
        }
    }
    Err("Blender is not installed or could not be detected. Install the free Blender desktop application, then set its blender.exe path in OFFIC8 Studio Settings → External tools.".into())
}

#[command]
pub fn blender_status(blender_path: Option<String>) -> BlenderStatus {
    match find_blender(blender_path) {
        Ok(path) => BlenderStatus { installed: true, path: Some(path.to_string_lossy().into_owned()) },
        Err(_) => BlenderStatus { installed: false, path: None }
    }
}

#[command]
pub fn blender_convert_glb_to_fbx(glb_base64: String, output_name: String, blender_path: Option<String>) -> Result<String, String> {
    let blender = find_blender(blender_path)?;
    let glb = STANDARD.decode(glb_base64).map_err(|e| format!("Invalid GLB data: {e}"))?;
    if glb.is_empty() || glb.len() > 250 * 1024 * 1024 { return Err("GLB input is empty or exceeds the 250 MB conversion limit.".into()); }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis();
    let work = std::env::temp_dir().join(format!("offic8studio-fbx-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&work).map_err(|e| format!("Could not create conversion folder: {e}"))?;
    let input = work.join("source.glb");
    let output = work.join("converted.fbx");
    let script = work.join("convert.py");
    fs::write(&input, glb).map_err(|e| format!("Could not write temporary GLB: {e}"))?;
    let py = r#"import bpy, sys
args = sys.argv[sys.argv.index("--") + 1:]
source, target = args[0], args[1]
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.ops.import_scene.gltf(filepath=source)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.fbx(filepath=target, use_selection=False, object_types={'MESH','ARMATURE','EMPTY'}, bake_anim=True, add_leaf_bones=False, path_mode='AUTO')
"#;
    fs::write(&script, py).map_err(|e| format!("Could not write Blender conversion script: {e}"))?;
    let result = Command::new(&blender).arg("--background").arg("--factory-startup").arg("--python").arg(&script).arg("--").arg(&input).arg(&output).output()
        .map_err(|e| format!("Could not start Blender: {e}"))?;
    if !result.status.success() || !output.is_file() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        let stdout = String::from_utf8_lossy(&result.stdout);
        let detail = if !stderr.trim().is_empty() { stderr.to_string() } else { stdout.to_string() };
        let _ = fs::remove_dir_all(&work);
        return Err(format!("Blender FBX conversion failed. {detail}"));
    }
    let bytes = fs::read(&output).map_err(|e| format!("Could not read converted FBX: {e}"))?;
    let _ = fs::remove_dir_all(&work);
    let _safe_name = Path::new(&output_name).file_stem().and_then(|s| s.to_str()).unwrap_or("character");
    Ok(STANDARD.encode(bytes))
}
