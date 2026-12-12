mod hunyuan;\nmod local3d;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            hunyuan::hunyuan_save_credentials,
            hunyuan::hunyuan_credential_status,
            hunyuan::hunyuan_submit_image,
            hunyuan::hunyuan_query_job
        ])
        .run(tauri::generate_context!())
        .expect("error while running CharaStudio");
}
