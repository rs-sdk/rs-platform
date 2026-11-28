//! SQLite-backed [`NoteRepository`] built on SQLx.

use crate::StorageError;
use async_trait::async_trait;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use starter_application::notes::{NoteRepository, RepositoryError};
use starter_domain::{NewNote, Note};
use std::str::FromStr;

const MIGRATIONS: &str = "
CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
";

/// SQLite implementation of the application note port.
///
/// `connect` accepts any SQLx SQLite URL (`sqlite::memory:`, `sqlite://path/to.db`,
/// `sqlite:path/to.db`). Migrations run automatically on connect.
#[derive(Debug, Clone)]
pub struct SqliteNoteRepository {
    pool: SqlitePool,
}

impl SqliteNoteRepository {
    pub async fn connect(url: &str) -> Result<Self, StorageError> {
        let options = SqliteConnectOptions::from_str(url)
            .map_err(|err| StorageError::Database(err.to_string()))?
            .create_if_missing(true);
        // `:memory:` databases are per-connection; keep a single connection so
        // all queries see the same database.
        let max_connections = if url.contains(":memory:") { 1 } else { 5 };
        let pool = SqlitePoolOptions::new()
            .max_connections(max_connections)
            .connect_with(options)
            .await
            .map_err(|err| StorageError::Database(err.to_string()))?;
        sqlx::query(MIGRATIONS)
            .execute(&pool)
            .await
            .map_err(|err| StorageError::Database(err.to_string()))?;
        Ok(Self { pool })
    }

    /// Repository backed by a single in-memory database, for tests.
    pub async fn in_memory() -> Result<Self, StorageError> {
        Self::connect("sqlite::memory:").await
    }
}

fn repo_err(err: sqlx::Error) -> RepositoryError {
    RepositoryError(err.to_string())
}

fn row_to_note(row: &sqlx::sqlite::SqliteRow) -> Result<Note, RepositoryError> {
    Ok(Note {
        id: row.try_get("id").map_err(repo_err)?,
        title: row.try_get("title").map_err(repo_err)?,
        body: row.try_get("body").map_err(repo_err)?,
        created_at: row.try_get("created_at").map_err(repo_err)?,
        updated_at: row.try_get("updated_at").map_err(repo_err)?,
    })
}

#[async_trait]
impl NoteRepository for SqliteNoteRepository {
    async fn create(&self, note: NewNote) -> Result<Note, RepositoryError> {
        let row = sqlx::query(
            "INSERT INTO notes (title, body, created_at, updated_at)
             VALUES (?, ?, ?, ?)
             RETURNING id, title, body, created_at, updated_at",
        )
        .bind(&note.title)
        .bind(&note.body)
        .bind(note.created_at)
        .bind(note.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(repo_err)?;
        row_to_note(&row)
    }

    async fn update(&self, id: i64, note: NewNote) -> Result<Option<Note>, RepositoryError> {
        let row = sqlx::query(
            "UPDATE notes SET title = ?, body = ?, updated_at = ?
             WHERE id = ?
             RETURNING id, title, body, created_at, updated_at",
        )
        .bind(&note.title)
        .bind(&note.body)
        .bind(note.updated_at)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(repo_err)?;
        row.as_ref().map(row_to_note).transpose()
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM notes WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(repo_err)?;
        Ok(result.rows_affected() > 0)
    }

    async fn list(&self) -> Result<Vec<Note>, RepositoryError> {
        let rows =
            sqlx::query("SELECT id, title, body, created_at, updated_at FROM notes ORDER BY id")
                .fetch_all(&self.pool)
                .await
                .map_err(repo_err)?;
        rows.iter().map(row_to_note).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::SqliteNoteRepository;
    use starter_application::notes::NoteRepository;
    use starter_domain::NewNote;

    #[tokio::test]
    async fn sqlite_repository_round_trips_notes() {
        let repo = SqliteNoteRepository::in_memory()
            .await
            .expect("in-memory repository connects");

        let first = repo
            .create(NewNote::new("first", "body", 10).expect("valid"))
            .await
            .expect("insert succeeds");
        let second = repo
            .create(NewNote::new("second", "", 20).expect("valid"))
            .await
            .expect("insert succeeds");

        assert_eq!(first.id, 1);
        assert_eq!(second.id, 2);
        assert_eq!(first.title, "first");
        assert_eq!(first.created_at, 10);

        let notes = repo.list().await.expect("list succeeds");
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].title, "first");
        assert_eq!(notes[1].title, "second");
    }

    #[tokio::test]
    async fn sqlite_repository_updates_and_deletes() {
        let repo = SqliteNoteRepository::in_memory()
            .await
            .expect("in-memory repository connects");
        let created = repo
            .create(NewNote::new("before", "body", 1).expect("valid"))
            .await
            .expect("insert succeeds");

        let updated = repo
            .update(
                created.id,
                NewNote::new("after", "edited", 99).expect("valid"),
            )
            .await
            .expect("update succeeds")
            .expect("note exists");
        assert_eq!(updated.title, "after");
        assert_eq!(updated.created_at, 1);
        assert_eq!(updated.updated_at, 99);

        assert!(
            repo.update(4242, NewNote::new("x", "", 0).expect("valid"))
                .await
                .expect("update succeeds")
                .is_none()
        );
        assert!(repo.delete(created.id).await.expect("delete succeeds"));
        assert!(!repo.delete(created.id).await.expect("delete succeeds"));
        assert!(repo.list().await.expect("list succeeds").is_empty());
    }

    #[tokio::test]
    async fn sqlite_repository_persists_across_reconnect() {
        let path = std::env::temp_dir().join(format!("starter-notes-{}.db", std::process::id()));
        let url = format!("sqlite://{}", path.display());

        let repo = SqliteNoteRepository::connect(&url)
            .await
            .expect("connect succeeds");
        repo.create(NewNote::new("persisted", "body", 1).expect("valid"))
            .await
            .expect("insert succeeds");
        drop(repo);

        let repo = SqliteNoteRepository::connect(&url)
            .await
            .expect("reconnect succeeds");
        let notes = repo.list().await.expect("list succeeds");
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "persisted");

        let _ = std::fs::remove_file(&path);
    }
}
