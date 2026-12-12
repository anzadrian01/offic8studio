use base64::Engine;
use reqwest::multipart::{Form, Part};
use serde_json::Value;
use std::{fs, time::{SystemTime, UNIX_EPOCH}};
use tauri::{command, AppHandle, Manager};

const MODLY_BASE: &str = "http://127.0.0.1:8765";

#[command]
pub async fn modly_status() -> Result<String, String> {
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(2))
        .timeout(std::time::Duration::from_secs(5))
        .build().map_err(|e| e.to_string())?;
    let response = client.get(format!("{MODLY_BASE}/health")).send().await
        .map_err(|_| "Modly is not running. Open the Modly desktop app, then refresh this connection.".to_string())?;
    if !response.status().is_success() {
        return Err(format!("Modly health check returned HTTP {}.", response.status()));
    }
    let health: Value = response.json().await.map_err(|e| format!("Invalid Modly health response: {e}"))?;
    if health.get("service").and_then(Value::as_str) != Some("modly") {
        return Err("The service on port 8765 is not Modly.".into());
    }
    Ok("Connected to local Modly API (127.0.0.1:8765).".into())
}

#[command]
pub async fn modly_generate(
    app: AppHandle,
    image_base64: String,
    image_mime: Option<String>,
    model_id: String,
) -> Result<String, String> {
    if image_base64.is_empty() || image_base64.len() > 20_000_000 {
        return Err("Choose a non-empty reference image under approximately 15 MB.".into());
    }
    let model_id = model_id.trim().to_string();
    if model_id.is_empty() || model_id.len() > 120 || model_id.contains('/') || model_id.contains('\\\\') || model_id.contains('\\n') {
        return Err("Enter a valid Modly model ID.".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(image_base64)
        .map_err(|e| format!("Invalid image data: {e}"))?;
    let mime = image_mime.unwrap_or_else(|| "image/png".into());
    if !mime.starts_with("image/") {
        return Err("The reference file must be an image.".into());
    }
    let extension = match mime.as_str() {
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        _ => "png",
    };
    let part = Part::bytes(bytes).file_name(format!("character-reference.{extension}"))
        .mime_str(&mime).map_err(|e| format!("Invalid image type: {e}"))?;
    let form = Form::new()
        .part("image", part)
        .text("model_id", model_id)
        .text("collection", "CharaStudio")
        .text("remesh", "quad")
        .text("enable_texture", "true")
        .text("texture_resolution", "2048");

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(180))
        .build().map_err(|e| e.to_string())?;

    let submitted = client.post(format!("{MODLY_BASE}/generate/from-image"))
        .multipart(form).send().await
        .map_err(|e| format!("Could not submit to Modly: {e}. Make sure Modly is open."))?;
    let status = submitted.status();
    let body = submitted.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Modly rejected the generation request (HTTP {status}): {}", body.chars().take(1800).collect::<String>()));
    }
    let job: Value = serde_json::from_str(&body).map_err(|e| format!("Modly returned an invalid job response: {e}"))?;
    let job_id = job.get("job_id").and_then(Value::as_str)
        .ok_or_else(|| format!("Modly did not return a job ID: {body}"))?;

    let mut output_url = String::new();
    for _ in 0..900 {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let response = client.get(format!("{MODLY_BASE}/generate/status/{job_id}")).send().await
            .map_err(|e| format!("Lost connection while checking the Modly job: {e}"))?;
        let http_status = response.status();
        let current: Value = response.json().await
            .map_err(|e| format!("Could not read Modly job status: {e}"))?;
        if !http_status.is_success() {
            return Err(format!("Modly status check failed (HTTP {http_status}): {current}"));
        }
        match current.get("status").and_then(Value::as_str).unwrap_or("unknown") {
            "done" => {
                output_url = current.get("output_url").and_then(Value::as_str)
                    .ok_or_else(|| "Modly finished but did not provide an output file.".to_string())?.to_string();
                break;
            }
            "error" => return Err(current.get("error").and_then(Value::as_str)
                .unwrap_or("Modly generation failed without an error message.").to_string()),
            "cancelled" => return Err("The Modly generation was cancelled.".into()),
            _ => {}
        }
    }
    if output_url.is_empty() {
        return Err("Modly generation timed out after 30 minutes. Check the Modly app for its job status.".into());
    }
    if !output_url.starts_with("/workspace/") {
        return Err("Modly returned an unexpected output path; the file was not downloaded.".into());
    }
    let downloaded = client.get(format!("{MODLY_BASE}{output_url}")).send().await
        .map_err(|e| format!("Could not download the generated GLB from Modly: {e}"))?;
    if !downloaded.status().is_success() {
        return Err(format!("Modly output download failed (HTTP {}).", downloaded.status()));
    }
    let glb = downloaded.bytes().await.map_err(|e| format!("Could not read generated GLB: {e}"))?;
    if glb.len() < 20 || glb.len() > 500 * 1024 * 1024 || &glb[0..4] != b"glTF" {
        return Err("Modly output is not a valid GLB file or exceeds the 500 MB safety limit.".into());
    }
    let data_dir = app.path().app_data_dir().map_err(|e| format!("Cannot access CharaStudio data folder: {e}"))?
        .join("modly-output");
    fs::create_dir_all(&data_dir).map_err(|e| format!("Cannot create Modly output folder: {e}"))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis();
    let output = data_dir.join(format!("charastudio-character-{stamp}.glb"));
    fs::write(&output, glb).map_err(|e| format!("Could not save generated character: {e}"))?;
    Ok(output.to_string_lossy().to_string())
}
