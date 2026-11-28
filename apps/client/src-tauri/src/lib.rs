mod commands;

use starter_application::notes::NoteRepository;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    starter_infrastructure::init_tracing();

    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let database_url = format!("sqlite://{}", data_dir.join("notes.db").display());
            let repository = tauri::async_runtime::block_on(
                starter_storage::SqliteNoteRepository::connect(&database_url),
            )
            .map_err(|err| err.to_string())?;
            app.manage(Arc::new(repository) as Arc<dyn NoteRepository>);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::health,
            commands::notes_list,
            commands::notes_create,
            commands::notes_update,
            commands::notes_delete
        ])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
