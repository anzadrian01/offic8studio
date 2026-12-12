mod hunyuan;
mod local3d;
mod blender;
mod modly;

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
            hunyuan::hunyuan_query_job,
            local3d::local3d_engine_status,
            local3d::local3d_generate,
            blender::blender_status,
            blender::blender_convert_glb_to_fbx,
            modly::modly_status,
            modly::modly_start,
            modly::modly_generate
        ])
        .run(tauri::generate_context!())
        .expect("error while running OFFIC8 Studio");
}
