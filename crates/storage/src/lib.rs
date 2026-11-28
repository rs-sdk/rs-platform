//! Storage boundary. Keep database-specific types out of application/domain crates.
//!
//! Repository ports are defined by `starter-application`; this crate provides
//! implementations. `SqliteNoteRepository` is the current persistent backend.

use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

pub mod sqlite;

pub use sqlite::SqliteNoteRepository;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    LockPoisoned,
    Database(String),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LockPoisoned => write!(f, "storage lock poisoned"),
            Self::Database(message) => write!(f, "storage error: {message}"),
        }
    }
}

impl std::error::Error for StorageError {}

pub trait KeyValueStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError>;
    fn set(&self, key: String, value: Vec<u8>) -> Result<(), StorageError>;
}

#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    values: Arc<RwLock<BTreeMap<String, Vec<u8>>>>,
}

impl KeyValueStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        self.values
            .read()
            .map(|values| values.get(key).cloned())
            .map_err(|_| StorageError::LockPoisoned)
    }

    fn set(&self, key: String, value: Vec<u8>) -> Result<(), StorageError> {
        self.values
            .write()
            .map(|mut values| {
                values.insert(key, value);
            })
            .map_err(|_| StorageError::LockPoisoned)
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyValueStore, MemoryStore};

    #[test]
    fn memory_store_round_trips_values() {
        let store = MemoryStore::default();
        store
            .set("theme".into(), b"dark".to_vec())
            .expect("write succeeds");
        assert_eq!(
            store.get("theme").expect("read succeeds"),
            Some(b"dark".to_vec())
        );
    }
}
