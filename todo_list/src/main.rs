mod structs;
mod storage;

use clap::Parser;
use structs::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    let res = match cli.command {
        Commands::Add { name } => match storage::add_task(name) {
            Ok(id) => {
                println!("Added task with id: {}", id);
                Ok(())
            }
            Err(e) => Err(e),
        },

        Commands::Delete { id } => {
            println!("Deleting task: {}", id);
            storage::delete_task(id)
        }

        Commands::Done { id } => {
            println!("Marking task done: {}", id);
            storage::mark_done(id)
        }

        Commands::List => storage::list_tasks(),
    };

    if let Err(e) = res {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}