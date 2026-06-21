use clap::{Parser, Subcommand, ValueEnum};

use crate::error::{Result, TaskflowError};
use crate::models::{NewTask, Priority, SortField, TaskQuery};
use crate::repository::{JsonFileRepository, TaskRepository};
use crate::service::TaskService;

#[derive(Parser)]
#[command(
    name = "taskflow",
    about = "A CLI task manager built to learn Rust fundamentals",
    version
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Add a new task
    Add {
        /// Task description
        title: String,

        /// Priority level: low, medium, high
        #[arg(short, long, default_value = "medium")]
        priority: PriorityArg,
    },

    /// List tasks
    List {
        /// Filter by status
        #[arg(short, long, default_value = "all")]
        status: StatusFilter,

        /// Sort by id or priority
        #[arg(long, default_value = "id")]
        sort: SortArg,

        /// Search tasks by title (case-insensitive)
        #[arg(short, long)]
        search: Option<String>,
    },

    /// Search tasks by title
    Search {
        /// Text to find in task titles
        query: String,
    },

    /// Mark a task as done
    Done {
        /// Task ID
        id: u32,
    },

    /// Remove a task permanently
    Remove {
        /// Task ID
        id: u32,
    },

    /// Show task statistics
    Stats,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum PriorityArg {
    Low,
    Medium,
    High,
}

impl From<PriorityArg> for Priority {
    fn from(value: PriorityArg) -> Self {
        match value {
            PriorityArg::Low => Priority::Low,
            PriorityArg::Medium => Priority::Medium,
            PriorityArg::High => Priority::High,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub enum StatusFilter {
    All,
    Pending,
    Done,
}

impl StatusFilter {
    fn into_status(self) -> Option<crate::models::Status> {
        match self {
            StatusFilter::All => None,
            StatusFilter::Pending => Some(crate::models::Status::Pending),
            StatusFilter::Done => Some(crate::models::Status::Done),
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub enum SortArg {
    Id,
    Priority,
}

impl From<SortArg> for SortField {
    fn from(value: SortArg) -> Self {
        match value {
            SortArg::Id => SortField::Id,
            SortArg::Priority => SortField::Priority,
        }
    }
}

pub fn run(cli: Cli) -> Result<()> {
    run_with_repository(cli, JsonFileRepository::default())
}

pub fn run_with_repository<R: TaskRepository>(cli: Cli, repository: R) -> Result<()> {
    let mut service = TaskService::bootstrap(repository)?;

    match cli.command {
        Command::Add { title, priority } => {
            let task = service.add(
                NewTask::builder()
                    .title(title)
                    .priority(priority.into())
                    .build(),
            );
            service.persist()?;
            println!("Added task [{}]: {task}", task.priority);
        }
        Command::List {
            status,
            sort,
            search,
        } => {
            print_task_list(&service, build_query(status, sort, search.as_deref()));
        }
        Command::Search { query } => {
            print_task_list(
                &service,
                TaskQuery::new().search(&query).sort_by(SortField::Priority),
            );
        }
        Command::Done { id } => {
            let task = service
                .mark_done(id)
                .ok_or(TaskflowError::NotFound(id))?;
            service.persist()?;
            println!("Completed task #{}: {}", task.id, task.title);
        }
        Command::Remove { id } => {
            let task = service.remove(id).ok_or(TaskflowError::NotFound(id))?;
            service.persist()?;
            println!("Removed task #{}: {}", task.id, task.title);
        }
        Command::Stats => {
            print_stats(service.store());
        }
    }

    Ok(())
}

fn build_query(status: StatusFilter, sort: SortArg, search: Option<&str>) -> TaskQuery<'_> {
    let mut query = TaskQuery::new().sort_by(sort.into());

    if let Some(status) = status.into_status() {
        query = query.status(status);
    }

    if let Some(term) = search {
        query = query.search(term);
    }

    query
}

fn print_stats(store: &crate::models::TaskStore) {
    println!("Task statistics");
    println!("  Total:   {}", store.tasks.len());
    println!("  Pending: {}", store.pending_count());
    println!("  Done:    {}", store.done_count());
}

fn print_task_list<R: TaskRepository>(service: &TaskService<R>, query: TaskQuery<'_>) {
    let tasks = service.query(&query);

    if tasks.is_empty() {
        println!("No tasks found.");
        return;
    }

    println!("{:<6} {:<8} {:<8} {}", "ID", "STATUS", "PRIORITY", "TITLE");
    for task in tasks {
        println!("{task}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Priority;

    #[test]
    fn run_with_in_memory_repository() {
        let dir = tempfile::tempdir().unwrap();
        let repo = JsonFileRepository::new(dir.path().join("tasks.json"));

        let add = Cli {
            command: Command::Add {
                title: "Test task".into(),
                priority: PriorityArg::High,
            },
        };
        run_with_repository(add, repo.clone()).unwrap();

        let list = Cli {
            command: Command::List {
                status: StatusFilter::All,
                sort: SortArg::Id,
                search: None,
            },
        };
        run_with_repository(list, repo).unwrap();
    }

    #[test]
    fn priority_parses_from_string() {
        assert_eq!("med".parse::<Priority>().unwrap(), Priority::Medium);
    }
}
