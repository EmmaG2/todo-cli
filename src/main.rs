mod cli;
mod storage;
mod task;

use clap::Parser;
use cli::{Cli, Commands};
use storage::{default_path, load, save};
use task::Task;

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let path = default_path();

    match cli.command {
        Commands::Add { title } => {
            let mut tasks = load(&path)?;
            let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let task = Task::new(next_id, title);
            println!("Tarea agregada: [{}] {}", task.id, task.title);
            tasks.push(task);
            save(&path, &tasks)
        }
        Commands::List => {
            let tasks = load(&path)?;
            if tasks.is_empty() {
                println!("No hay tareas.");
            } else {
                for task in &tasks {
                    let status = if task.done { "✓" } else { "○" };
                    println!("[{}] {} {}", task.id, status, task.title);
                }
            }
            Ok(())
        }
        Commands::Done { id } => {
            let mut tasks = load(&path)?;
            match tasks.iter_mut().find(|t| t.id == id) {
                Some(task) => {
                    task.done = true;
                    println!("Tarea {} marcada como completada.", id);
                    save(&path, &tasks)
                }
                None => Err(format!("No se encontró la tarea con ID {id}")),
            }
        }
        Commands::Delete { id } => {
            let mut tasks = load(&path)?;
            let len_before = tasks.len();
            tasks.retain(|t| t.id != id);
            if tasks.len() == len_before {
                return Err(format!("No se encontró la tarea con ID {id}"));
            }
            println!("Tarea {} eliminada.", id);
            save(&path, &tasks)
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
