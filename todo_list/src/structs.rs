use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Task {
    pub id: Uuid,
    pub name: String,
    pub done: bool,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a task
    Add { name: String },

    /// Delete a task by id
    Delete { id: Uuid },

    /// Mark a task done by id
    Done { id: Uuid },

    /// List all tasks
    List,
}