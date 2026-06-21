use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::TaskflowError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
}

impl Priority {
    pub fn weight(self) -> u8 {
        match self {
            Priority::Low => 1,
            Priority::Medium => 2,
            Priority::High => 3,
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "low"),
            Priority::Medium => write!(f, "medium"),
            Priority::High => write!(f, "high"),
        }
    }
}

impl FromStr for Priority {
    type Err = TaskflowError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "low" => Ok(Priority::Low),
            "medium" | "med" => Ok(Priority::Medium),
            "high" => Ok(Priority::High),
            other => Err(TaskflowError::InvalidInput(format!(
                "unknown priority '{other}'. Use low, medium, or high."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Pending,
    Done,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Pending => write!(f, "pending"),
            Status::Done => write!(f, "done"),
        }
    }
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

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "#{:<4} {:<8} {:<8} {}",
            self.id, self.status, self.priority, self.title
        )
    }
}

/// Input for creating a task — built with the builder pattern before the store assigns an ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTask {
    pub title: String,
    pub priority: Priority,
}

#[derive(Debug, Default)]
pub struct NewTaskBuilder {
    title: Option<String>,
    priority: Priority,
}

impl NewTask {
    pub fn builder() -> NewTaskBuilder {
        NewTaskBuilder::default()
    }
}

impl NewTaskBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn build(self) -> NewTask {
        NewTask {
            title: self
                .title
                .unwrap_or_else(|| "Untitled task".to_string()),
            priority: self.priority,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortField {
    #[default]
    Id,
    Priority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TaskQuery<'a> {
    pub status: Option<Status>,
    pub search: Option<&'a str>,
    pub sort: SortField,
}

impl<'a> TaskQuery<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    pub fn search(mut self, term: &'a str) -> Self {
        self.search = Some(term);
        self
    }

    pub fn sort_by(mut self, field: SortField) -> Self {
        self.sort = field;
        self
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

    pub fn add(&mut self, task: NewTask) -> Task {
        self.add_task(task.title, task.priority)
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

    /// Iterator pipeline: filter by status/search, then sort — idiomatic Rust collections work.
    pub fn query<'a>(&'a self, query: &TaskQuery<'_>) -> Vec<&'a Task> {
        let search = query.search.map(str::to_lowercase);

        let mut tasks: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|task| query.status.is_none_or(|status| task.status == status))
            .filter(|task| {
                search.as_ref().is_none_or(|term| {
                    task.title.to_lowercase().contains(term)
                })
            })
            .collect();

        match query.sort {
            SortField::Id => tasks.sort_by_key(|task| task.id),
            SortField::Priority => {
                tasks.sort_by(|left, right| right.priority.cmp(&left.priority));
            }
        }

        tasks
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
    fn query_filters_and_sorts_by_priority() {
        let mut store = TaskStore::new();
        store.add_task("Low priority".into(), Priority::Low);
        store.add_task("High priority".into(), Priority::High);
        store.add_task("Medium priority".into(), Priority::Medium);

        let results = store.query(&TaskQuery::new().sort_by(SortField::Priority));

        assert_eq!(results.len(), 3);
        assert_eq!(results[0].priority, Priority::High);
        assert_eq!(results[2].priority, Priority::Low);
    }

    #[test]
    fn query_search_is_case_insensitive() {
        let mut store = TaskStore::new();
        store.add_task("Learn Rust Traits".into(), Priority::Medium);
        store.add_task("Buy groceries".into(), Priority::Low);

        let results = store.query(&TaskQuery::new().search("rust"));

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Learn Rust Traits");
    }

    #[test]
    fn builder_sets_fields() {
        let task = NewTask::builder()
            .title("Read chapter 10")
            .priority(Priority::High)
            .build();

        assert_eq!(task.title, "Read chapter 10");
        assert_eq!(task.priority, Priority::High);
    }

    #[test]
    fn priority_from_str_accepts_aliases() {
        assert_eq!("med".parse::<Priority>().unwrap(), Priority::Medium);
        assert_eq!("HIGH".parse::<Priority>().unwrap(), Priority::High);
    }
}
