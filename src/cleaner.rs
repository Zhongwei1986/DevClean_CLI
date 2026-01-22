use anyhow::Result;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;

pub fn delete_directories(paths: Vec<PathBuf>) -> Result<()> {
    let total = paths.len();
    let progress_bar = ProgressBar::new(total as u64);
    progress_bar.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} {msg}")?
            .progress_chars("#>-"),
    );

    let mut failed = Vec::new();

    for (_idx, path) in paths.into_iter().enumerate() {
        progress_bar.set_message(format!("Deleting {}...", path.display().to_string().dimmed()));

        match std::fs::remove_dir_all(&path) {
            Ok(_) => {
                progress_bar.inc(1);
            }
            Err(e) => {
                failed.push((path, e));
                progress_bar.inc(1);
            }
        }
    }

    progress_bar.finish_with_message("✓ Deletion complete");

    if !failed.is_empty() {
        println!("\n{}", "⚠️  Some directories could not be deleted:".yellow().bold());
        for (path, error) in failed {
            println!("  {} {}", "✗".red(), format!("{}: {}", path.display(), error).red());
        }
    }

    Ok(())
}
