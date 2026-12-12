use base64::Engine;
use reqwest::multipart::{Form, Part};
use serde_json::Value;
use std::{fs, path::PathBuf, process::Command, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::{command, AppHandle, Manager};

fn modly_port() -> u16 {
    if let Some(root) = std::env::var_os("APPDATA").map(PathBuf::from) {
        if let Ok(value) = fs::read_to_string(root.join("Modly").join("api-port")) {
            if let Ok(port) = value.trim().parse::<u16>() {
                if port > 0 { return port; }
            }
        }
    }
    8765
}

fn modly_base() -> String { format!("http://127.0.0.1:{}", modly_port()) }

fn find_modly_exe() -> Option<PathBuf> {
    for key in ["OFFIC8_MODLY_EXE", "MODLY_EXE"] {
        if let Ok(path) = std::env::var(key) {
            let candidate = PathBuf::from(path);
            if candidate.is_file() { return Some(candidate); }
        }
    }
    if let Ok(current) = std::env::current_exe() {
        if let Some(root) = current.parent() {
            for candidate in [root.join("engines").join("modly").join("Modly.exe"), root.join("Modly").join("Modly.exe")] {
                if candidate.is_file() { return Some(candidate); }
            }
        }
    }
    for root in [std::env::var_os("ProgramFiles"), std::env::var_os("ProgramW6432")] {
        if let Some(root) = root {
            let candidate = PathBuf::from(root).join("Modly").join("Modly.exe");
            if candidate.is_file() { return Some(candidate); }
        }
    }
    None
}

async fn is_modly_ready(client: &reqwest::Client) -> bool {
    client.get(format!("{}/health", modly_base())).send().await
        .map(|response| response.status().is_success()).unwrap_or(false)
}

#[command]
pub async fn modly_status() -> Result<String, String> {
    let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(5)).build().map_err(|e| e.to_string())?;
    let base = modly_base();
    let response = client.get(format!("{base}/health")).send().await
        .map_err(|_| format!("Modly is not running. Launch it from OFFIC8 Studio. Local API: {base}."))?;
    if !response.status().is_success() { return Err(format!("Modly health check returned HTTP {} at {base}.", response.status())); }
    Ok(format!("Connected to Modly local API at {base}."))
}

#[command]
pub async fn modly_start() -> Result<String, String> {
    let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(4)).build().map_err(|e| e.to_string())?;
    if is_modly_ready(&client).await { return Ok(format!("Modly is already running at {}.", modly_base())); }
    let exe = find_modly_exe().ok_or_else(|| "Modly was not found. Install Modly or set OFFIC8_MODLY_EXE to its Modly.exe path. The OFFIC8 Studio installer does not bundle Modly or its multi-gigabyte model weights.".to_string())?;
    Command::new(&exe).spawn().map_err(|e| format!("Could not start Modly at {}: {e}", exe.display()))?;
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if is_modly_ready(&client).await { return Ok(format!("Modly started and is ready at {}.", modly_base())); }
    }
    Err("Modly was launched, but its local API did not become ready within 60 seconds. Check the Modly window and startup logs.".into())
}

#[command]
pub async fn modly_generate(app: AppHandle, image_base64: String, image_mime: Option<String>, model_id: String) -> Result<String, String> {
    if image_base64.is_empty() || image_base64.len() > 20_000_000 { return Err("Choose a non-empty reference image under approximately 15 MB.".into()); }
    let model_id = model_id.trim().to_string();
    if model_id.is_empty() || model_id.len() > 120 || model_id.chars().any(char::is_control) { return Err("Enter a valid installed Modly model ID.".into()); }
    let bytes = base64::engine::general_purpose::STANDARD.decode(image_base64).map_err(|e| format!("Invalid image data: {e}"))?;
    let mime = image_mime.unwrap_or_else(|| "image/png".into());
    if !["image/png", "image/jpeg", "image/webp"].contains(&mime.as_str()) { return Err("Use a PNG, JPEG, or WEBP reference image.".into()); }
    let extension = match mime.as_str() { "image/jpeg" => "jpg", "image/webp" => "webp", _ => "png" };
    let part = Part::bytes(bytes).file_name(format!("character-reference.{extension}")).mime_str(&mime).map_err(|e| format!("Invalid image type: {e}"))?;
    let form = Form::new().part("image", part).text("model_id", model_id)
        .text("collection", "OFFIC8 Studio").text("remesh", "quad")
        .text("enable_texture", "true").text("texture_resolution", "2048");
    let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(180)).build().map_err(|e| e.to_string())?;
    let base = modly_base();
    let submitted = client.post(format!("{base}/generate/from-image")).multipart(form).send().await
        .map_err(|e| format!("Could not submit to Modly at {base}: {e}. Start Modly and check its local API."))?;
    let status = submitted.status();
    let body = submitted.text().await.unwrap_or_default();
    if !status.is_success() { return Err(format!("Modly rejected the request (HTTP {status}): {}", body.chars().take(1800).collect::<String>())); }
    let job: Value = serde_json::from_str(&body).map_err(|e| format!("Modly returned an invalid job response: {e}"))?;
    let job_id = job.get("job_id").and_then(Value::as_str).ok_or_else(|| format!("Modly did not return a job ID: {body}"))?;
    let mut output_url = String::new();
    for _ in 0..900 {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let response = client.get(format!("{base}/generate/status/{job_id}")).send().await.map_err(|e| format!("Lost connection while checking the Modly job: {e}"))?;
        let http_status = response.status();
        let current: Value = response.json().await.map_err(|e| format!("Could not read Modly job status: {e}"))?;
        if !http_status.is_success() { return Err(format!("Modly status check failed (HTTP {http_status}): {current}")); }
        match current.get("status").and_then(Value::as_str).unwrap_or("unknown") {
            "done" => { output_url = current.get("output_url").and_then(Value::as_str).ok_or_else(|| "Modly finished but did not provide an output file.".to_string())?.to_string(); break; }
            "error" => return Err(current.get("error").and_then(Value::as_str).unwrap_or("Modly generation failed without an error message.").to_string()),
            "cancelled" => return Err("The Modly generation was cancelled.".into()),
            _ => {}
        }
    }
    if output_url.is_empty() { return Err("Modly generation timed out after 30 minutes. Check Modly's job history.".into()); }
    if !output_url.starts_with("/workspace/") || output_url.contains("..") { return Err("Modly returned an unexpected output path; the file was not downloaded.".into()); }
    let downloaded = client.get(format!("{base}{output_url}")).send().await.map_err(|e| format!("Could not download the generated GLB from Modly: {e}"))?;
    if !downloaded.status().is_success() { return Err(format!("Modly output download failed (HTTP {}).", downloaded.status())); }
    let glb = downloaded.bytes().await.map_err(|e| format!("Could not read generated GLB: {e}"))?;
    if glb.len() < 20 || glb.len() > 500 * 1024 * 1024 || &glb[0..4] != b"glTF" { return Err("Modly output is not a valid GLB file or exceeds the 500 MB safety limit.".into()); }
    let data_dir = app.path().app_data_dir().map_err(|e| format!("Cannot access OFFIC8 Studio data folder: {e}"))?.join("modly-output");
    fs::create_dir_all(&data_dir).map_err(|e| format!("Cannot create Modly output folder: {e}"))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis();
    let output = data_dir.join(format!("offic8-character-{stamp}.glb"));
    fs::write(&output, glb).map_err(|e| format!("Could not save generated character: {e}"))?;
    Ok(output.to_string_lossy().to_string())
}
