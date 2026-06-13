use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, TaskflowError};
use crate::models::TaskStore;

const DATA_FILE: &str = "tasks.json";

pub fn data_path() -> PathBuf {
    dirs_path().join(DATA_FILE)
}

fn dirs_path() -> PathBuf {
    if let Some(data_dir) = dirs_data_local_dir() {
        let taskflow_dir = data_dir.join("taskflow");
        let _ = fs::create_dir_all(&taskflow_dir);
        taskflow_dir
    } else {
        PathBuf::from(".")
    }
}

fn dirs_data_local_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

pub fn load_store(path: &Path) -> Result<TaskStore> {
    if !path.exists() {
        return Ok(TaskStore::new());
    }

    let contents = fs::read_to_string(path)?;
    let store = serde_json::from_str(&contents)?;
    Ok(store)
}

pub fn save_store(path: &Path, store: &TaskStore) -> Result<()> {
    let json = serde_json::to_string_pretty(store)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn load_default_store() -> Result<TaskStore> {
    load_store(&data_path())
}

pub fn save_default_store(store: &TaskStore) -> Result<()> {
    save_store(&data_path(), store)
}

pub fn parse_priority(value: &str) -> Result<crate::models::Priority> {
    match value.to_lowercase().as_str() {
        "low" => Ok(crate::models::Priority::Low),
        "medium" | "med" => Ok(crate::models::Priority::Medium),
        "high" => Ok(crate::models::Priority::High),
        other => Err(TaskflowError::InvalidInput(format!(
            "unknown priority '{other}'. Use low, medium, or high."
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Priority, Status};

    #[test]
    fn round_trip_store_through_json_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");

        let mut store = TaskStore::new();
        store.add_task("Read The Book".into(), Priority::Low);
        save_store(&path, &store).unwrap();

        let loaded = load_store(&path).unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.tasks[0].title, "Read The Book");
        assert_eq!(loaded.tasks[0].status, Status::Pending);
    }

    #[test]
    fn missing_file_returns_empty_store() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing.json");

        let store = load_store(&path).unwrap();
        assert!(store.tasks.is_empty());
        assert_eq!(store.next_id, 1);
    }
}
