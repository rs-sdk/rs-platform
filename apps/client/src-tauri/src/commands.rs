use starter_contracts::HealthResponse;

#[tauri::command]
pub fn health() -> HealthResponse {
    starter_application::health()
}
