use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::models::TaskStore;
use crate::storage::{data_path, load_store, save_store};

/// Abstraction over task persistence — swap JSON for SQLite later without touching business logic.
pub trait TaskRepository {
    fn load(&self) -> Result<TaskStore>;
    fn save(&self, store: &TaskStore) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct JsonFileRepository {
    path: PathBuf,
}

impl JsonFileRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
        }
    }

    pub fn default_path() -> Self {
        Self::new(data_path())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Default for JsonFileRepository {
    fn default() -> Self {
        Self::default_path()
    }
}

impl TaskRepository for JsonFileRepository {
    fn load(&self) -> Result<TaskStore> {
        load_store(&self.path)
    }

    fn save(&self, store: &TaskStore) -> Result<()> {
        save_store(&self.path, store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Priority;

    #[test]
    fn repository_round_trips_through_trait() {
        let dir = tempfile::tempdir().unwrap();
        let repo = JsonFileRepository::new(dir.path().join("tasks.json"));

        let mut store = TaskStore::new();
        store.add_task("Trait-backed storage".into(), Priority::High);
        repo.save(&store).unwrap();

        let loaded = repo.load().unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.tasks[0].title, "Trait-backed storage");
    }
}
