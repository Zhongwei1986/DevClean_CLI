use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use walkdir::WalkDir;
use crate::types::Candidate;

pub fn analyze_candidates(candidates: Vec<Candidate>, _verbose: bool) -> Result<Vec<Candidate>> {
    if candidates.is_empty() {
        return Ok(candidates);
    }

    let progress_bar = ProgressBar::new(candidates.len() as u64);
    progress_bar.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len}")?
            .progress_chars("#>-"),
    );

    // Use rayon to calculate sizes in parallel
    let analyzed: Vec<Candidate> = candidates
        .into_par_iter()
        .map(|mut candidate| {
            candidate.size = calculate_dir_size(&candidate.path);
            if let Ok(metadata) = fs::metadata(&candidate.path) {
                if let Ok(modified) = metadata.modified() {
                    if let Ok(duration) = modified.elapsed() {
                        candidate.modified = chrono::Local::now() - chrono::Duration::from_std(duration).unwrap_or_default();
                    }
                }
            }
            progress_bar.inc(1);
            candidate
        })
        .collect();

    progress_bar.finish_with_message("✓ Analysis complete");
    Ok(analyzed)
}

fn calculate_dir_size(path: &std::path::Path) -> u64 {
    WalkDir::new(path)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum()
}
