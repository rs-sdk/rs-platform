mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    starter_infrastructure::init_tracing();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::health])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
