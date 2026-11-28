//! Platform-independent domain types.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingSystem {
    Macos,
    Windows,
    Linux,
    Android,
    Ios,
    Unknown,
}

/// Maximum accepted title length, in characters.
pub const MAX_NOTE_TITLE_LEN: usize = 200;
/// Maximum accepted body length, in characters.
pub const MAX_NOTE_BODY_LEN: usize = 10_000;

/// A persisted note. `created_at`/`updated_at` are Unix timestamps in seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// A note before persistence; the store assigns `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewNote {
    pub title: String,
    pub body: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteError {
    EmptyTitle,
    TitleTooLong,
    BodyTooLong,
}

impl NewNote {
    pub fn new(
        title: impl Into<String>,
        body: impl Into<String>,
        now: i64,
    ) -> Result<Self, NoteError> {
        let title = title.into();
        let body = body.into();
        if title.trim().is_empty() {
            return Err(NoteError::EmptyTitle);
        }
        if title.chars().count() > MAX_NOTE_TITLE_LEN {
            return Err(NoteError::TitleTooLong);
        }
        if body.chars().count() > MAX_NOTE_BODY_LEN {
            return Err(NoteError::BodyTooLong);
        }
        Ok(Self {
            title,
            body,
            created_at: now,
            updated_at: now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_NOTE_TITLE_LEN, NewNote, NoteError};

    #[test]
    fn new_note_accepts_valid_input() {
        let note = NewNote::new("  Title  ", "body", 42).expect("valid note");
        assert_eq!(note.title, "  Title  ");
        assert_eq!(note.created_at, 42);
        assert_eq!(note.updated_at, 42);
    }

    #[test]
    fn new_note_rejects_blank_title() {
        assert_eq!(NewNote::new("   ", "body", 0), Err(NoteError::EmptyTitle));
    }

    #[test]
    fn new_note_rejects_overlong_fields() {
        let long_title = "t".repeat(MAX_NOTE_TITLE_LEN + 1);
        assert_eq!(
            NewNote::new(long_title, "body", 0),
            Err(NoteError::TitleTooLong)
        );
        let long_body = "b".repeat(super::MAX_NOTE_BODY_LEN + 1);
        assert_eq!(
            NewNote::new("title", long_body, 0),
            Err(NoteError::BodyTooLong)
        );
    }
}
