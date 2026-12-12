use hmac::{Hmac, Mac};
use keyring::Entry;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::command;

type HmacSha256 = Hmac<Sha256>;
const SERVICE: &str = "hunyuan";
const HOST: &str = "hunyuan.intl.tencentcloudapi.com";
const VERSION: &str = "2023-09-01";
const REGION: &str = "ap-guangzhou";

fn credential_entry(name: &str) -> Result<Entry, String> {
    // Keep the legacy Windows Credential Manager service key so existing saved Tencent keys remain available after rebranding.\n    Entry::new("CharaStudio", name).map_err(|e| format!("Windows credential store: {e}"))
}

#[command]
pub fn hunyuan_save_credentials(secret_id: String, secret_key: String) -> Result<(), String> {
    if secret_id.trim().is_empty() || secret_key.trim().is_empty() {
        return Err("Enter both Tencent SecretId and SecretKey.".into());
    }
    credential_entry("tencent-secret-id")?.set_password(secret_id.trim())
        .map_err(|e| format!("Could not save SecretId to Windows Credential Manager: {e}"))?;
    credential_entry("tencent-secret-key")?.set_password(secret_key.trim())
        .map_err(|e| format!("Could not save SecretKey to Windows Credential Manager: {e}"))?;

    // Verify both values can be read back before reporting success to the UI.
    let saved_id = credential_entry("tencent-secret-id")?.get_password()
        .map_err(|e| format!("SecretId was written but could not be read back from Windows Credential Manager: {e}"))?;
    let saved_key = credential_entry("tencent-secret-key")?.get_password()
        .map_err(|e| format!("SecretKey was written but could not be read back from Windows Credential Manager: {e}"))?;
    if saved_id != secret_id.trim() || saved_key != secret_key.trim() {
        return Err("Windows Credential Manager returned values that do not match the saved Tencent credentials.".into());
    }
    Ok(())
}

#[command]
pub fn hunyuan_credential_status() -> Result<bool, String> {
    let id = credential_entry("tencent-secret-id")?.get_password().is_ok();
    let key = credential_entry("tencent-secret-key")?.get_password().is_ok();
    Ok(id && key)
}

fn sha256_hex(input: &[u8]) -> String {
    hex::encode(Sha256::digest(input))
}

fn hmac(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

async fn signed_request(action: &str, payload: Value) -> Result<Value, String> {
    let secret_id = credential_entry("tencent-secret-id")?.get_password()
        .map_err(|e| format!("Cannot read Tencent SecretId from Windows Credential Manager: {e}. Re-enter and save the credentials in Image-to-3D settings."))?;
    let secret_key = credential_entry("tencent-secret-key")?.get_password()
        .map_err(|e| format!("Cannot read Tencent SecretKey from Windows Credential Manager: {e}. Re-enter and save the credentials in Image-to-3D settings."))?;

    let body = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?.as_secs();
    let date = chrono_date(timestamp);
    let content_type = "application/json; charset=utf-8";
    let canonical_headers = format!("content-type:{}\nhost:{}\n", content_type, HOST);
    let signed_headers = "content-type;host";
    let canonical_request = format!("POST\n/\n\n{}\n{}\n{}", canonical_headers, signed_headers, sha256_hex(body.as_bytes()));
    let scope = format!("{}/{}/tc3_request", date, SERVICE);
    let string_to_sign = format!("TC3-HMAC-SHA256\n{}\n{}\n{}", timestamp, scope, sha256_hex(canonical_request.as_bytes()));
    let secret_date = hmac(format!("TC3{}", secret_key).as_bytes(), date.as_bytes());
    let secret_service = hmac(&secret_date, SERVICE.as_bytes());
    let secret_signing = hmac(&secret_service, b"tc3_request");
    let signature = hex::encode(hmac(&secret_signing, string_to_sign.as_bytes()));
    let authorization = format!("TC3-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}", secret_id, scope, signed_headers, signature);

    let response = reqwest::Client::new()
        .post(format!("https://{}/", HOST))
        .header("Authorization", authorization)
        .header("Content-Type", content_type)
        .header("Host", HOST)
        .header("X-TC-Action", action)
        .header("X-TC-Version", VERSION)
        .header("X-TC-Region", REGION)
        .header("X-TC-Timestamp", timestamp.to_string())
        .header("X-TC-Language", "en-US")
        .body(body)
        .send().await.map_err(|e| format!("Tencent request failed: {e}"))?;
    let status = response.status();
    let data: Value = response.json().await.map_err(|e| format!("Invalid Tencent response: {e}"))?;
    if !status.is_success() {
        return Err(format!("Tencent HTTP {}: {}", status, data));
    }
    if let Some(error) = data.pointer("/Response/Error") {
        return Err(format!("Tencent API error: {}", error));
    }
    if let Some(response) = data.get("Response") {
        let code = response.get("ErrorCode").and_then(Value::as_str).unwrap_or("");
        let message = response.get("ErrorMessage").and_then(Value::as_str).unwrap_or("");
        if !code.is_empty() || !message.is_empty() {
            return Err(format!("Tencent task error: {} — {}", code, message));
        }
    }
    Ok(data)
}

fn chrono_date(timestamp: u64) -> String {
    // UTC calendar date derived without an additional date/time dependency.
    let days = (timestamp / 86_400) as i64;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 { year += 1; }
    format!("{:04}-{:02}-{:02}", year, month, day)
}

#[command]
pub async fn hunyuan_submit_image(image_base64: String, result_format: Option<String>, enable_pbr: Option<bool>) -> Result<Value, String> {
    let encoded_len = image_base64.len();
    if encoded_len == 0 || encoded_len > 8_400_000 {
        return Err("Image must be non-empty and no larger than approximately 6 MB before Base64 encoding.".into());
    }
    let format = result_format.unwrap_or_else(|| "GLB".into()).to_uppercase();
    if !["GLB", "FBX", "OBJ", "STL", "USDZ"].contains(&format.as_str()) {
        return Err("Unsupported output format. Choose GLB, FBX, OBJ, STL, or USDZ.".into());
    }
    signed_request("SubmitHunyuanTo3DRapidJob", json!({
        "ImageBase64": image_base64,
        "ResultFormat": format,
        "EnablePBR": enable_pbr.unwrap_or(true)
    })).await
}

#[command]
pub async fn hunyuan_query_job(job_id: String) -> Result<Value, String> {
    if job_id.trim().is_empty() { return Err("Job ID is required.".into()); }
    signed_request("QueryHunyuanTo3DRapidJob", json!({ "JobId": job_id.trim() })).await
}
