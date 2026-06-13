use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Pending,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub status: Status,
}

impl Task {
    pub fn new(id: u32, title: String, priority: Priority) -> Self {
        Self {
            id,
            title,
            priority,
            status: Status::Pending,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskStore {
    pub next_id: u32,
    pub tasks: Vec<Task>,
}

impl TaskStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            tasks: Vec::new(),
        }
    }

    pub fn add_task(&mut self, title: String, priority: Priority) -> Task {
        let id = self.next_id;
        self.next_id += 1;
        let task = Task::new(id, title, priority);
        self.tasks.push(task.clone());
        task
    }

    pub fn mark_done(&mut self, id: u32) -> Option<Task> {
        self.tasks
            .iter_mut()
            .find(|task| task.id == id)
            .map(|task| {
                task.status = Status::Done;
                task.clone()
            })
    }

    pub fn remove_task(&mut self, id: u32) -> Option<Task> {
        if let Some(index) = self.tasks.iter().position(|task| task.id == id) {
            Some(self.tasks.remove(index))
        } else {
            None
        }
    }

    pub fn pending_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.status == Status::Pending)
            .count()
    }

    pub fn done_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.status == Status::Done)
            .count()
    }
}

impl Default for TaskStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_task_assigns_incrementing_ids() {
        let mut store = TaskStore::new();
        let first = store.add_task("Learn ownership".into(), Priority::High);
        let second = store.add_task("Write tests".into(), Priority::Medium);

        assert_eq!(first.id, 1);
        assert_eq!(second.id, 2);
        assert_eq!(store.tasks.len(), 2);
    }

    #[test]
    fn mark_done_updates_status() {
        let mut store = TaskStore::new();
        store.add_task("Ship project".into(), Priority::High);

        let updated = store.mark_done(1).unwrap();
        assert_eq!(updated.status, Status::Done);
        assert_eq!(store.done_count(), 1);
    }

    #[test]
    fn remove_task_returns_none_for_missing_id() {
        let mut store = TaskStore::new();
        assert!(store.remove_task(99).is_none());
    }
}
