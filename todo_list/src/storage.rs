use crate::structs::Task;
use std::fs;
use std::error::Error;
use uuid::Uuid;

const TASKS_FILE: &str = "tasks.json";

pub fn create_db() -> Result<(), Box<dyn Error>> {
    if !std::path::Path::new(TASKS_FILE).exists() {
        fs::write(TASKS_FILE, "[]")?;
    }
    Ok(())
}

pub fn read_tasks() -> Result<Vec<Task>, Box<dyn Error>> {
    create_db()?;
    let data = fs::read_to_string(TASKS_FILE)?;
    let tasks: Vec<Task> = serde_json::from_str(&data)?;
    Ok(tasks)
}

pub fn write_tasks(tasks: &Vec<Task>) -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(TASKS_FILE, json)?;
    Ok(())
}

pub fn add_task(name: String) -> Result<Uuid, Box<dyn Error>> {
    let mut tasks = read_tasks()?;
    let task = Task {
        id: Uuid::new_v4(),
        name,
        done: false,
    };
    let id = task.id;
    tasks.push(task);
    write_tasks(&tasks)?;
    Ok(id)
}

pub fn delete_task(id: Uuid) -> Result<(), Box<dyn Error>> {
    let mut tasks = read_tasks()?;
    let orig = tasks.len();
    tasks.retain(|t| t.id != id);
    if tasks.len() == orig {
        Err(format!("No task with id {id} found").into())
    } else {
        write_tasks(&tasks)?;
        Ok(())
    }
}

pub fn mark_done(id: Uuid) -> Result<(), Box<dyn Error>> {
    let mut tasks = read_tasks()?;
    let mut found = false;
    for t in tasks.iter_mut() {
        if t.id == id {
            t.done = true;
            found = true;
            break;
        }
    }
    if !found {
        return Err(format!("No task with id {id} found").into());
    }
    write_tasks(&tasks)?;
    Ok(())
}

pub fn list_tasks() -> Result<(), Box<dyn Error>> {
    let tasks = read_tasks()?;
    if tasks.is_empty() {
        println!("No tasks found.");
        return Ok(());
    }
    for t in tasks {
        let status = if t.done { "x" } else { " " };
        println!("[{}] {} ({})", status, t.name, t.id);
    }
    Ok(())
}
