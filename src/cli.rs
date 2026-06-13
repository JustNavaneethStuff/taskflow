use clap::{Parser, Subcommand, ValueEnum};

use crate::error::{Result, TaskflowError};
use crate::models::{Priority, Status, Task, TaskStore};
use crate::storage::{load_default_store, save_default_store};

#[derive(Parser)]
#[command(
    name = "taskflow",
    about = "A simple CLI task manager built to learn Rust fundamentals",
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

pub fn run(cli: Cli) -> Result<()> {
    let mut store = load_default_store()?;

    match cli.command {
        Command::Add { title, priority } => {
            let task = store.add_task(title, priority.into());
            save_default_store(&store)?;
            print_task_added(&task);
        }
        Command::List { status } => {
            print_task_list(&store, status);
        }
        Command::Done { id } => {
            let task = store
                .mark_done(id)
                .ok_or(TaskflowError::NotFound(id))?;
            save_default_store(&store)?;
            print_task_done(&task);
        }
        Command::Remove { id } => {
            let task = store
                .remove_task(id)
                .ok_or(TaskflowError::NotFound(id))?;
            save_default_store(&store)?;
            print_task_removed(&task);
        }
        Command::Stats => {
            print_stats(&store);
        }
    }

    Ok(())
}

fn print_task_added(task: &Task) {
    println!(
        "Added task #{} [{}]: {}",
        task.id,
        task.priority.label(),
        task.title
    );
}

fn print_task_done(task: &Task) {
    println!("Completed task #{}: {}", task.id, task.title);
}

fn print_task_removed(task: &Task) {
    println!("Removed task #{}: {}", task.id, task.title);
}

fn print_stats(store: &TaskStore) {
    println!("Task statistics");
    println!("  Total:   {}", store.tasks.len());
    println!("  Pending: {}", store.pending_count());
    println!("  Done:    {}", store.done_count());
}

fn print_task_list(store: &TaskStore, filter: StatusFilter) {
    let tasks: Vec<&Task> = store
        .tasks
        .iter()
        .filter(|task| match filter {
            StatusFilter::All => true,
            StatusFilter::Pending => task.status == Status::Pending,
            StatusFilter::Done => task.status == Status::Done,
        })
        .collect();

    if tasks.is_empty() {
        println!("No tasks found.");
        return;
    }

    println!("{:<6} {:<8} {:<8} {}", "ID", "STATUS", "PRIORITY", "TITLE");
    for task in tasks {
        let status = match task.status {
            Status::Pending => "pending",
            Status::Done => "done",
        };
        println!(
            "{:<6} {:<8} {:<8} {}",
            task.id,
            status,
            task.priority.label(),
            task.title
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::parse_priority;

    #[test]
    fn parse_priority_accepts_aliases() {
        assert_eq!(parse_priority("med").unwrap(), Priority::Medium);
        assert_eq!(parse_priority("HIGH").unwrap(), Priority::High);
    }
}
