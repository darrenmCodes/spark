use clap::{Parser, Subcommand};
use chrono::Local;
use rand::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use colored::*;

#[derive(Serialize, Deserialize, Debug)]
struct Idea {
    text: String,
    date: String,
}

const FILE_PATH: &str = "ideas.json";

#[derive(Parser)]
#[command(
    name = "Spark", 
    about = "A simple idea logger CLI", 
    version, 
    author = "Darren Maher"
)]

struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add { text: Vec<String> },
    List,
    Random,
    Search { term: String },
    Remove { index: usize },
}

fn load_ideas() -> Vec<Idea> {
    let data = fs::read_to_string(FILE_PATH).unwrap_or_else(|_| "[]".to_string());
    serde_json::from_str(&data).unwrap_or_default()
}

fn save_ideas(ideas: &Vec<Idea>) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(ideas).expect("serialize ideas");

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(FILE_PATH)?;

    file.write_all(json.as_bytes())
}


fn cmd_add(text_parts: Vec<String>) {
    if text_parts.is_empty() {
        eprintln!("Usage: spark add <text...>");
        return;
    }

    let text = text_parts.join(" ");

    let mut ideas = load_ideas();

    ideas.push(Idea {
        text,
        date: Local::now().format("%b %e, %Y %H:%M").to_string(),
    });

    if let Err(e) = save_ideas(&ideas) {
        eprintln!("Failed to save ideas: {e}");
        return;
    }

    println!("{}","✨ Idea saved!".green());
}

fn cmd_list() {
    let ideas = load_ideas();

    if ideas.is_empty() {
        println!("{}","No ideas yet!".yellow());
        return;
    }

    for(i, idea) in ideas.iter().enumerate() {
            println!("{}. {} ({})", 
            (i+1).to_string().cyan(), 
            idea.text, 
            idea.date.dimmed()
        );
    }
}

fn cmd_random() {
    let ideas = load_ideas();

    if let Some(pick) = ideas.choose(&mut rand::rng()) {
        println!("{} ({})", pick.text, pick.date);
    } else {
        println!("No ideas yet!")
    }
}

fn cmd_search(term: String) {
    let term_lc = term.to_lowercase();
    let ideas = load_ideas();

    let mut count = 0;

    for idea in ideas.iter() {
        if idea.text.to_lowercase().contains(&term_lc) {
            println!("• {}  ({})", idea.text, idea.date);
            count += 1;
        }
    }

    if count == 0 {
        println!("No matches for \"{term}\"");
    }
}

fn cmd_remove(index: usize) {
    let mut ideas = load_ideas();

    if ideas.is_empty() {
        println!("No ideas to remove!");
        return;
    }

    if index == 0 || index > ideas.len() {
        println!("Invalid index. Run `spark list` to see available ideas.");
    }

    print!("Are you sure you want to delete this idea? ({}/{}): ","y".green(),"n".red());
    io::stdout().flush().unwrap();

    let mut answer = String::new();
    io::stdin().read_line(&mut answer).unwrap();

    if answer.trim().to_lowercase() != "y" {
        println!("Cancelled.");
        return;
    }

    let removed = ideas.remove(index - 1);

    if let Err(e) = save_ideas(&ideas) {
        eprintln!("Failed to save updated list: {e}");
        return;
    }

    println!("{} {}","🗑️ Removed:".red(), removed.text);
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Add { text } => cmd_add(text),

        Command::List => cmd_list(),

        Command::Random => cmd_random(),

        Command::Search { term } => cmd_search(term),

        Command::Remove { index } => cmd_remove(index),
    }
}
