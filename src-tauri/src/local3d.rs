use base64::Engine;
use std::{fs, path::PathBuf, process::Command, time::{SystemTime, UNIX_EPOCH}};
use tauri::{command, AppHandle, Manager};

fn find_modelado_cli() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("OFFIC8_MODELADO_CLI").or_else(|_| std::env::var("CHARASTUDIO_MODELADO_CLI")) {
        let p = PathBuf::from(path);
        if p.is_file() { return Some(p); }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local).join("Programs").join("Modelado").join("modelado-cli.exe");
        if p.is_file() { return Some(p); }
    }
    #[cfg(target_os = "windows")]
    if let Ok(found) = Command::new("where.exe").arg("modelado-cli.exe").output() {
        if found.status.success() {
            if let Some(line) = String::from_utf8_lossy(&found.stdout).lines().next() {
                let p = PathBuf::from(line.trim());
                if p.is_file() { return Some(p); }
            }
        }
    }
    None
}

#[command]
pub fn local3d_engine_status() -> Result<String, String> {
    find_modelado_cli()
        .map(|p| p.to_string_lossy().to_string())
        .ok_or_else(|| "Local engine not found. Install Modelado (free, local, AMD DirectML/CPU) and restart OFFIC8 Studio. Or set OFFIC8_MODELADO_CLI to modelado-cli.exe.".into())
}

#[command]
pub async fn local3d_generate(app: AppHandle, image_base64: String, image_mime: Option<String>, provider: Option<String>) -> Result<String, String> {
    if image_base64.is_empty() || image_base64.len() > 16_000_000 {
        return Err("Choose a non-empty image under approximately 12 MB.".into());
    }
    let engine = find_modelado_cli().ok_or_else(|| "Local engine not found. Install Modelado and restart OFFIC8 Studio.".to_string())?;
    let provider = provider.unwrap_or_else(|| "auto".into()).to_lowercase();
    if !["auto", "dml", "cpu"].contains(&provider.as_str()) {
        return Err("Provider must be auto, dml, or cpu.".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(image_base64)
        .map_err(|e| format!("Invalid image data: {e}"))?;
    let data_dir = app.path().app_data_dir().map_err(|e| format!("Cannot access OFFIC8 Studio data folder: {e}"))?
        .join("image-to-3d");
    fs::create_dir_all(&data_dir).map_err(|e| format!("Cannot create local generation folder: {e}"))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis();
    let extension = match image_mime.as_deref().unwrap_or("image/png") { "image/jpeg" => "jpg", "image/webp" => "webp", _ => "png" };
    let input = data_dir.join(format!("reference-{stamp}.{extension}"));
    let output = data_dir.join(format!("offic8studio-{stamp}.glb"));
    fs::write(&input, bytes).map_err(|e| format!("Cannot save reference image locally: {e}"))?;

    let result = tauri::async_runtime::spawn_blocking(move || {
        let run = Command::new(&engine)
            .arg("object")
            .arg(&input)
            .arg("-o")
            .arg(&output)
            .arg("--provider")
            .arg(&provider)
            .output();
        let _ = fs::remove_file(&input);
        let run = run.map_err(|e| format!("Could not start Modelado local engine: {e}"))?;
        if !run.status.success() {
            let stderr = String::from_utf8_lossy(&run.stderr);
            let stdout = String::from_utf8_lossy(&run.stdout);
            let detail = if !stderr.trim().is_empty() { stderr } else { stdout };
            return Err(format!("Local 3D generation failed ({}): {}", run.status, detail.chars().rev().take(5000).collect::<String>().chars().rev().collect::<String>()));
        }
        if !output.is_file() {
            return Err("The local engine finished but did not produce a GLB file.".into());
        }
        Ok(output.to_string_lossy().to_string())
    }).await.map_err(|e| format!("Local generation worker failed: {e}"))??;
    Ok(result)
}
