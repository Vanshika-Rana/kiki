mod error;
mod explain;
mod history;
mod parser;
mod pet_pixel;
mod runner;
mod tui;

use clap::{Parser, Subcommand};
use colored::Colorize;
use error::Result;
use pet_pixel::Mood;
use std::collections::HashSet;

#[derive(Parser)]
#[command(
    name = "kiki",
    version,
    about = "Kiki the crab explains your Rust errors, softly"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a project and let Kiki explain any errors
    Check {
        /// Folder of the Rust project
        #[arg(default_value = ".")]
        path: String,
    },
    /// Explain one error code, for example E0382
    Explain { code: String },
    /// Show the errors you meet most often
    Stats,
    /// Open Kiki's live screen
    Watch {
        /// Folder of the Rust project
        #[arg(default_value = ".")]
        path: String,
    },
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("{} {}", "Kiki is confused:".red().bold(), e);
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Check { path } => check(&path),
        Command::Explain { code } => explain_code(&code),
        Command::Stats => stats(),
        Command::Watch { path } => tui::run(&path),
    }
}

fn print_pet(mood: Mood) {
    print!("{}", mood.art());
    println!("{}\n", mood.paint(mood.line()).bold());
}

fn print_explanation(e: &explain::Explanation) {
    println!("  {} {}", e.code.yellow().bold(), e.title.bold());
    println!("  {} {}", "Kiki says:".cyan(), e.plain);
    println!("  {} {}", "Try:".green(), e.fix);
}

fn check(path: &str) -> Result<()> {
    let explanations = explain::load()?;

    let diagnostics = runner::run_check(path)?;
    let total = diagnostics.len();
    print_pet(Mood::from_error_count(total));

    let mut explained = HashSet::new();
    for (i, d) in diagnostics.iter().enumerate() {
        println!(
            "{}  {}",
            format!("error {} of {}", i + 1, total).red().bold(),
            d.location.dimmed()
        );
        println!("  {}", d.message);

        if let Some(code) = &d.code {
            match explanations.get(code) {
                Some(e) if explained.insert(code.clone()) => print_explanation(e),
                Some(_) => println!("  {} (explained above)", code.yellow()),
                None => println!(
                    "  {} Kiki doesn't know this one yet. Try: rustc --explain {}",
                    code.yellow(),
                    code
                ),
            }
        } else {
            println!(
                "  {} This one is a typing mistake, like a missing bracket, quote or semicolon. Look at the line shown above and check that every ( [ {{ \" has a partner.",
                "Kiki says:".cyan()
            );
        }
        println!();
    }

    let codes: Vec<String> = diagnostics.iter().filter_map(|d| d.code.clone()).collect();
    history::record(&codes)?;
    Ok(())
}

fn stats() -> Result<()> {
    let counts = history::load()?;
    if counts.is_empty() {
        println!("Kiki's notebook is empty. Run `kiki check` on a project first!");
        return Ok(());
    }
    let explanations = explain::load()?;
    let top = history::top(&counts, 5);
    let biggest = top[0].1;

    println!("{}", "Errors you meet most often".bold());
    for (code, n) in top {
        let bar = "█".repeat(((n * 20 / biggest).max(1)) as usize);
        let title = explanations
            .get(&code)
            .map(|e| e.title.as_str())
            .unwrap_or("");
        println!(
            "  {}  {:>3}  {}  {}",
            code.yellow().bold(),
            n,
            bar.red(),
            title
        );
    }
    Ok(())
}

fn explain_code(code: &str) -> Result<()> {
    let explanations = explain::load()?;
    match explanations.get(&code.to_uppercase()) {
        Some(e) => print_explanation(e),
        None => println!(
            "Kiki doesn't know {} yet. Try: rustc --explain {}",
            code, code
        ),
    }
    Ok(())
}
