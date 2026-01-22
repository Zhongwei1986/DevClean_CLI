use anyhow::Result;
use indicatif::ProgressBar;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use crate::rules::is_cache_directory;
use crate::types::Candidate;
use crate::utils::format_path_for_display;

pub fn scan_directory(root_path: &PathBuf, verbose: bool) -> Result<Vec<Candidate>> {
    let candidates = Arc::new(Mutex::new(Vec::new()));
    let counter = Arc::new(Mutex::new(0));

    let spinner = ProgressBar::new_spinner();
    spinner.set_message("Scanning directories...");
    spinner.enable_steady_tick(std::time::Duration::from_millis(120));

    // Use jwalk for efficient parallel directory traversal
    for entry_result in jwalk::WalkDir::new(root_path)
        .skip_hidden(false)
        .into_iter()
    {
        if let Ok(entry) = entry_result {
            let file_name = entry.file_name.to_string_lossy().to_string();
            let entry_path = entry.path();
            
            // Check if it's a directory
            if entry.depth > 0 && entry_path.is_dir() {
                // Check if this directory matches our cache rules
                if let Some(cache_type) = is_cache_directory(&file_name, entry_path.parent().unwrap()) {
                    let abs_path = entry_path.canonicalize().unwrap_or_else(|_| entry_path.to_path_buf());
                    let mut cands = candidates.lock().unwrap();
                    cands.push(Candidate {
                        path: abs_path,
                        cache_type,
                        size: 0, // Will be calculated in analyzer phase
                        modified: chrono::Local::now(),
                    });

                    if verbose {
                        println!("  ✓ Found: {}", format_path_for_display(&entry_path));
                    }

                    let mut c = counter.lock().unwrap();
                    *c += 1;
                    spinner.set_message(format!("Found {} cache directories...", *c));
                }
            }
        }
    }

    spinner.finish_with_message("✓ Scan complete");

    let result = candidates.lock().unwrap().clone();
    Ok(result)
}
