use crate::error::Result;
use crate::models::{NewTask, Task, TaskQuery, TaskStore};
use crate::repository::TaskRepository;

/// Generic service layer — business operations decoupled from storage backend.
pub struct TaskService<R: TaskRepository> {
    repository: R,
    store: TaskStore,
}

impl<R: TaskRepository> TaskService<R> {
    pub fn bootstrap(repository: R) -> Result<Self> {
        let store = repository.load()?;
        Ok(Self { repository, store })
    }

    pub fn store(&self) -> &TaskStore {
        &self.store
    }

    pub fn store_mut(&mut self) -> &mut TaskStore {
        &mut self.store
    }

    pub fn add(&mut self, task: NewTask) -> Task {
        self.store.add_task(task.title, task.priority)
    }

    pub fn mark_done(&mut self, id: u32) -> Option<Task> {
        self.store.mark_done(id)
    }

    pub fn remove(&mut self, id: u32) -> Option<Task> {
        self.store.remove_task(id)
    }

    pub fn query(&self, query: &TaskQuery<'_>) -> Vec<&Task> {
        self.store.query(query)
    }

    pub fn persist(&self) -> Result<()> {
        self.repository.save(&self.store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Priority;
    use crate::repository::JsonFileRepository;

    #[test]
    fn service_persists_across_bootstrap() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        let repo = JsonFileRepository::new(&path);

        {
            let mut service = TaskService::bootstrap(repo.clone()).unwrap();
            service.add(NewTask::builder().title("Ship feature").priority(Priority::High).build());
            service.persist().unwrap();
        }

        let service = TaskService::bootstrap(repo).unwrap();
        assert_eq!(service.store().tasks.len(), 1);
    }
}
