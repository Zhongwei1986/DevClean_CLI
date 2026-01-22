use anyhow::Result;
use colored::Colorize;
use dialoguer::{Confirm, MultiSelect, Select};
use humansize::{format_size, DECIMAL};
use std::path::PathBuf;
use std::process::Command;
use chrono::Local;
use crate::types::Candidate;
use crate::utils::format_path_for_display;

pub fn interactive_select(candidates: &[Candidate]) -> Result<Vec<PathBuf>> {
    let mut selections: Vec<bool> = vec![false; candidates.len()];

    // Mark old directories as selected by default (older than 30 days)
    let now = Local::now();
    for (i, candidate) in candidates.iter().enumerate() {
        let age_days = (now - candidate.modified).num_days();
        if age_days > 30 {
            selections[i] = true;
        }
    }

    // Display items with formatted information
    let items: Vec<String> = candidates
        .iter()
        .enumerate()
        .map(|(_idx, c)| {
            let size_str = format_size(c.size, DECIMAL);
            let age_days = (now - c.modified).num_days();
            let age_str = if age_days > 365 {
                format!("{} years", age_days / 365).dimmed()
            } else if age_days > 30 {
                format!("{} days", age_days).red()
            } else if age_days > 7 {
                format!("{} days", age_days).yellow()
            } else {
                format!("{} days", age_days).green()
            };

            let path_display = format_path_for_display(&c.path);
            format!(
                "{} {} {} ({}) - {}",
                c.cache_type.icon(),
                c.cache_type.as_str().cyan(),
                path_display,
                size_str.yellow(),
                age_str
            )
        })
        .collect();

    // Try to use interactive mode, fallback to print + default selection
    match MultiSelect::new()
        .with_prompt("Select directories to delete (Space to toggle, Enter to confirm)")
        .items(&items)
        .defaults(&selections)
        .interact_opt()
    {
        Ok(Some(selected_indices)) => {
            let selected_paths: Vec<PathBuf> = selected_indices
                .into_iter()
                .map(|idx| candidates[idx].path.clone())
                .collect();
            Ok(selected_paths)
        }
        Ok(None) => {
            // User cancelled or no TTY
            println!("\n{}", "Cancelled by user or non-interactive mode".yellow());
            Ok(vec![])
        }
        Err(_) => {
            // Non-interactive mode - use default selections
            println!("\n{}", "💡 Running in non-interactive mode. Using default selections (directories older than 30 days):".yellow());
            for (i, item) in items.iter().enumerate() {
                if selections[i] {
                    println!("  ✓ {}", item);
                } else {
                    println!("  ✗ {}", item);
                }
            }
            let selected_paths: Vec<PathBuf> = selections
                .into_iter()
                .enumerate()
                .filter_map(|(i, selected)| {
                    if selected {
                        Some(candidates[i].path.clone())
                    } else {
                        None
                    }
                })
                .collect();
            Ok(selected_paths)
        }
    }
}

pub fn confirm_delete(paths: &[PathBuf]) -> Result<bool> {
    let total_size: u64 = paths
        .iter()
        .filter_map(|p| get_dir_size(p).ok())
        .sum();

    let size_str = humansize::format_size(total_size, DECIMAL);

    let message = format!(
        "Delete {} directories and free {} space? This action cannot be undone!",
        paths.len(),
        size_str.red().bold()
    );

    // Try interactive mode, fallback to auto-confirm in non-interactive
    match Confirm::new()
        .with_prompt(message)
        .default(false)
        .interact_opt()
    {
        Ok(Some(confirmed)) => Ok(confirmed),
        Ok(None) => {
            println!("{}", "Non-interactive mode: requiring explicit confirmation via environment variable.".yellow());
            Ok(false)
        }
        Err(_) => {
            println!("{}", "Non-interactive mode: skipping deletion confirmation.".yellow());
            Ok(false)
        }
    }
}

fn get_dir_size(path: &std::path::Path) -> Result<u64> {
    let size = walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum();
    Ok(size)
}

/// Open a folder in the system file explorer
pub fn open_in_explorer(path: &std::path::Path) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(path)
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()?;
    }
    Ok(())
}

/// Interactive menu to browse folders before deletion
pub fn browse_folders(candidates: &[Candidate]) -> Result<()> {
    let now = Local::now();
    
    loop {
        let items: Vec<String> = candidates
            .iter()
            .map(|c| {
                let size_str = format_size(c.size, DECIMAL);
                let age_days = (now - c.modified).num_days();
                let age_str = if age_days > 365 {
                    format!("{} years", age_days / 365)
                } else {
                    format!("{} days", age_days)
                };
                format!(
                    "{} {} {} ({}) - {}",
                    c.cache_type.icon(),
                    c.cache_type.as_str(),
                    c.path.display(),
                    size_str,
                    age_str
                )
            })
            .collect();

        let mut menu_items = items.clone();
        menu_items.push("← Back to main menu".to_string());

        println!("\n{}", "📂 Select a folder to open in file explorer:".cyan().bold());
        
        match Select::new()
            .items(&menu_items)
            .default(0)
            .interact_opt()
        {
            Ok(Some(idx)) => {
                if idx == candidates.len() {
                    // User selected "Back"
                    break;
                }
                let path = &candidates[idx].path;
                println!("Opening: {}", path.display().to_string().green());
                if let Err(e) = open_in_explorer(path) {
                    println!("{}", format!("Failed to open folder: {}", e).red());
                }
            }
            Ok(None) | Err(_) => {
                break;
            }
        }
    }
    Ok(())
}
