//! Note use cases shared by Tauri commands and Axum routes.

use async_trait::async_trait;
use starter_contracts::NoteDto;
use starter_domain::{NewNote, Note, NoteError};
use std::fmt;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Failure reported by a [`NoteRepository`] implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryError(pub String);

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "note repository error: {}", self.0)
    }
}

impl std::error::Error for RepositoryError {}

/// Errors returned by the note use cases.
#[derive(Debug)]
pub enum NoteServiceError {
    Validation(NoteError),
    NotFound,
    Repository(RepositoryError),
}

impl fmt::Display for NoteServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validation(err) => write!(f, "invalid note: {err:?}"),
            Self::NotFound => write!(f, "note not found"),
            Self::Repository(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for NoteServiceError {}

impl From<NoteError> for NoteServiceError {
    fn from(err: NoteError) -> Self {
        Self::Validation(err)
    }
}

impl From<RepositoryError> for NoteServiceError {
    fn from(err: RepositoryError) -> Self {
        Self::Repository(err)
    }
}

/// Port implemented by storage adapters (SQLite today, others later).
#[async_trait]
pub trait NoteRepository: Send + Sync {
    async fn create(&self, note: NewNote) -> Result<Note, RepositoryError>;
    /// Updates title/body/`updated_at`; `created_at` is preserved. Returns
    /// `None` when no note exists for `id`.
    async fn update(&self, id: i64, note: NewNote) -> Result<Option<Note>, RepositoryError>;
    /// Returns `true` when a note was deleted.
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
    async fn list(&self) -> Result<Vec<Note>, RepositoryError>;
}

/// Current Unix time in seconds.
pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn note_dto(note: &Note) -> NoteDto {
    NoteDto {
        id: note.id,
        title: note.title.clone(),
        body: note.body.clone(),
        created_at: note.created_at,
        updated_at: note.updated_at,
    }
}

/// Validates input and persists a new note through the repository port.
pub async fn create_note(
    repository: &dyn NoteRepository,
    title: &str,
    body: &str,
    now: i64,
) -> Result<NoteDto, NoteServiceError> {
    let new_note = NewNote::new(title, body, now)?;
    let note = repository.create(new_note).await?;
    Ok(note_dto(&note))
}

/// Lists all notes, oldest first.
pub async fn list_notes(repository: &dyn NoteRepository) -> Result<Vec<NoteDto>, NoteServiceError> {
    let notes = repository.list().await?;
    Ok(notes.iter().map(note_dto).collect())
}

/// Validates input and updates an existing note. `created_at` is preserved.
pub async fn update_note(
    repository: &dyn NoteRepository,
    id: i64,
    title: &str,
    body: &str,
    now: i64,
) -> Result<NoteDto, NoteServiceError> {
    let new_note = NewNote::new(title, body, now)?;
    let note = repository
        .update(id, new_note)
        .await?
        .ok_or(NoteServiceError::NotFound)?;
    Ok(note_dto(&note))
}

/// Deletes a note. Returns `false` when no note exists for `id`.
pub async fn delete_note(
    repository: &dyn NoteRepository,
    id: i64,
) -> Result<bool, NoteServiceError> {
    repository.delete(id).await.map_err(NoteServiceError::from)
}

/// In-memory [`NoteRepository`] for tests and local development.
#[derive(Debug)]
pub struct MemoryNoteRepository {
    state: Mutex<MemoryState>,
}

#[derive(Debug)]
struct MemoryState {
    notes: Vec<Note>,
    next_id: i64,
}

impl MemoryNoteRepository {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(MemoryState {
                notes: Vec::new(),
                next_id: 1,
            }),
        }
    }
}

impl Default for MemoryNoteRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl NoteRepository for MemoryNoteRepository {
    async fn create(&self, note: NewNote) -> Result<Note, RepositoryError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| RepositoryError("memory note store lock poisoned".to_owned()))?;
        let note = Note {
            id: state.next_id,
            title: note.title,
            body: note.body,
            created_at: note.created_at,
            updated_at: note.updated_at,
        };
        state.next_id += 1;
        state.notes.push(note.clone());
        Ok(note)
    }

    async fn update(&self, id: i64, note: NewNote) -> Result<Option<Note>, RepositoryError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| RepositoryError("memory note store lock poisoned".to_owned()))?;
        let Some(existing) = state.notes.iter_mut().find(|n| n.id == id) else {
            return Ok(None);
        };
        existing.title = note.title;
        existing.body = note.body;
        existing.updated_at = note.updated_at;
        Ok(Some(existing.clone()))
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| RepositoryError("memory note store lock poisoned".to_owned()))?;
        let before = state.notes.len();
        state.notes.retain(|n| n.id != id);
        Ok(state.notes.len() != before)
    }

    async fn list(&self) -> Result<Vec<Note>, RepositoryError> {
        let state = self
            .state
            .lock()
            .map_err(|_| RepositoryError("memory note store lock poisoned".to_owned()))?;
        Ok(state.notes.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MemoryNoteRepository, NoteRepository, NoteServiceError, create_note, delete_note,
        list_notes, update_note,
    };
    use starter_domain::NoteError;

    #[tokio::test]
    async fn create_and_list_notes_round_trip() {
        let repo = MemoryNoteRepository::new();
        let first = create_note(&repo, "first", "body", 1)
            .await
            .expect("create succeeds");
        let second = create_note(&repo, "second", "", 2)
            .await
            .expect("create succeeds");

        assert_eq!(first.id, 1);
        assert_eq!(second.id, 2);

        let notes = list_notes(&repo).await.expect("list succeeds");
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].title, "first");
        assert_eq!(notes[1].title, "second");
    }

    #[tokio::test]
    async fn create_note_rejects_invalid_input() {
        let repo = MemoryNoteRepository::new();
        let err = create_note(&repo, "  ", "body", 0)
            .await
            .expect_err("blank title rejected");
        assert!(matches!(
            err,
            NoteServiceError::Validation(NoteError::EmptyTitle)
        ));
    }

    #[tokio::test]
    async fn update_note_preserves_created_at() {
        let repo = MemoryNoteRepository::new();
        let created = create_note(&repo, "old", "body", 10)
            .await
            .expect("create succeeds");

        let updated = update_note(&repo, created.id, "new", "edited", 20)
            .await
            .expect("update succeeds");

        assert_eq!(updated.title, "new");
        assert_eq!(updated.body, "edited");
        assert_eq!(updated.created_at, created.created_at);
        assert_eq!(updated.updated_at, 20);
    }

    #[tokio::test]
    async fn update_and_delete_missing_note_report_not_found() {
        let repo = MemoryNoteRepository::new();
        let err = update_note(&repo, 99, "x", "y", 0)
            .await
            .expect_err("missing note rejected");
        assert!(matches!(err, NoteServiceError::NotFound));
        assert!(!delete_note(&repo, 99).await.expect("delete succeeds"));
    }

    #[tokio::test]
    async fn delete_note_removes_it_from_list() {
        let repo = MemoryNoteRepository::new();
        let note = create_note(&repo, "doomed", "", 0)
            .await
            .expect("create succeeds");

        assert!(delete_note(&repo, note.id).await.expect("delete succeeds"));
        assert!(list_notes(&repo).await.expect("list succeeds").is_empty());
    }

    #[tokio::test]
    async fn repository_is_object_safe() {
        let repo: &dyn NoteRepository = &MemoryNoteRepository::new();
        create_note(repo, "via dyn", "body", 0)
            .await
            .expect("dyn call succeeds");
    }
}
