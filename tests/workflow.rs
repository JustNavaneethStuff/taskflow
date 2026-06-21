use taskflow::cli::{Cli, Command, PriorityArg, SortArg, StatusFilter, run_with_repository};
use taskflow::models::{Priority, Status};
use taskflow::repository::{JsonFileRepository, TaskRepository};

#[test]
fn end_to_end_task_lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let repo = JsonFileRepository::new(dir.path().join("tasks.json"));

    run_with_repository(
        Cli {
            command: Command::Add {
                title: "Learn traits".into(),
                priority: PriorityArg::High,
            },
        },
        repo.clone(),
    )
    .unwrap();

    run_with_repository(
        Cli {
            command: Command::Add {
                title: "Learn generics".into(),
                priority: PriorityArg::Medium,
            },
        },
        repo.clone(),
    )
    .unwrap();

    run_with_repository(
        Cli {
            command: Command::Done { id: 1 },
        },
        repo.clone(),
    )
    .unwrap();

    run_with_repository(
        Cli {
            command: Command::List {
                status: StatusFilter::Pending,
                sort: SortArg::Priority,
                search: None,
            },
        },
        repo.clone(),
    )
    .unwrap();

    let store = repo.load().unwrap();
    assert_eq!(store.tasks.len(), 2);
    assert_eq!(store.tasks[0].status, Status::Done);
    assert_eq!(store.tasks[0].priority, Priority::High);
    assert_eq!(store.tasks[1].status, Status::Pending);
}

#[test]
fn search_finds_matching_tasks() {
    let dir = tempfile::tempdir().unwrap();
    let repo = JsonFileRepository::new(dir.path().join("tasks.json"));

    run_with_repository(
        Cli {
            command: Command::Add {
                title: "Write integration tests".into(),
                priority: PriorityArg::High,
            },
        },
        repo.clone(),
    )
    .unwrap();

    run_with_repository(
        Cli {
            command: Command::Search {
                query: "integration".into(),
            },
        },
        repo,
    )
    .unwrap();
}
