use starter_application::notes::{self, NoteRepository};
use starter_contracts::{CreateNoteRequest, HealthResponse, NoteDto};
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn health() -> HealthResponse {
    starter_application::health()
}

#[tauri::command]
pub async fn notes_list(notes: State<'_, Arc<dyn NoteRepository>>) -> Result<Vec<NoteDto>, String> {
    notes::list_notes(notes.inner().as_ref())
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn notes_create(
    notes: State<'_, Arc<dyn NoteRepository>>,
    request: CreateNoteRequest,
) -> Result<NoteDto, String> {
    notes::create_note(
        notes.inner().as_ref(),
        &request.title,
        &request.body,
        notes::unix_now(),
    )
    .await
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn notes_update(
    notes: State<'_, Arc<dyn NoteRepository>>,
    id: i64,
    request: CreateNoteRequest,
) -> Result<NoteDto, String> {
    notes::update_note(
        notes.inner().as_ref(),
        id,
        &request.title,
        &request.body,
        notes::unix_now(),
    )
    .await
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn notes_delete(
    notes: State<'_, Arc<dyn NoteRepository>>,
    id: i64,
) -> Result<bool, String> {
    notes::delete_note(notes.inner().as_ref(), id)
        .await
        .map_err(|err| err.to_string())
}
