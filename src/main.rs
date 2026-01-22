mod scanner;
mod rules;
mod analyzer;
mod ui;
mod cleaner;
mod types;
mod utils;

use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use dialoguer::Select;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "devclean")]
#[command(about = "A fast CLI tool to identify and remove build caches", long_about = None)]
struct Args {
    /// Path to scan (default: current directory)
    #[arg(default_value = ".")]
    path: String,

    /// Perform a dry run without actually deleting
    #[arg(short, long)]
    dry_run: bool,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let scan_path = PathBuf::from(&args.path);

    if !scan_path.exists() {
        eprintln!(
            "{}",
            format!("Error: Path '{}' does not exist", args.path).red()
        );
        return Ok(());
    }

    println!("{}", "🧹 DevClean - Build Cache Cleaner".cyan().bold());
    println!("{}", "=".repeat(50).cyan());

    // Phase 1: Scan
    println!(
        "\n{}",
        "📍 Scanning for build caches...".yellow().bold()
    );
    let candidates = scanner::scan_directory(&scan_path, args.verbose)?;

    if candidates.is_empty() {
        println!("{}", "✅ No cache directories found!".green().bold());
        return Ok(());
    }

    // Phase 2: Analyze
    println!("\n{}", "📊 Analyzing directory sizes...".yellow().bold());
    let mut candidates = analyzer::analyze_candidates(candidates, args.verbose)?;

    // Sort by size (largest first)
    candidates.sort_by(|a, b| b.size.cmp(&a.size));

    // Phase 3: Display and Select
    println!("\n{}", "🎯 Found cache directories:".yellow().bold());
    let selected = ui::interactive_select(&candidates)?;

    if selected.is_empty() {
        println!("{}", "❌ No directories selected for deletion".yellow());
        return Ok(());
    }

    // Phase 4: Action menu
    loop {
        println!(
            "\n{} {}",
            "📋 Selected".cyan().bold(),
            format!("{} directories", selected.len()).cyan()
        );

        let actions = vec![
            "🗑️  Delete selected directories",
            "📂 Browse folders in file explorer",
            "❌ Cancel and exit",
        ];

        let action = Select::new()
            .with_prompt("What would you like to do?")
            .items(&actions)
            .default(0)
            .interact_opt();

        match action {
            Ok(Some(0)) => {
                // Delete
                println!(
                    "\n{} {}",
                    "🗑️  Ready to delete".red().bold(),
                    format!("{} directories", selected.len()).red()
                );

                if args.dry_run {
                    println!("{}", "[DRY RUN] Would delete:".cyan());
                    for path in &selected {
                        println!("  - {}", path.display());
                    }
                    return Ok(());
                }

                let proceed = ui::confirm_delete(&selected)?;
                if !proceed {
                    println!("{}", "❌ Deletion cancelled".yellow());
                    continue; // Back to menu
                }

                cleaner::delete_directories(selected)?;
                println!("{}", "✅ Cleanup complete!".green().bold());
                return Ok(());
            }
            Ok(Some(1)) => {
                // Browse folders
                // Filter candidates to only show selected ones
                let selected_candidates: Vec<_> = candidates
                    .iter()
                    .filter(|c| selected.contains(&c.path))
                    .cloned()
                    .collect();
                ui::browse_folders(&selected_candidates)?;
            }
            Ok(Some(2)) | Ok(None) | Err(_) => {
                // Cancel
                println!("{}", "👋 Goodbye!".cyan());
                return Ok(());
            }
            _ => {}
        }
    }}