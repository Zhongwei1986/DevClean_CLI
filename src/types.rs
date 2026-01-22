use std::path::PathBuf;
use chrono::{DateTime, Local};

#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: PathBuf,
    pub cache_type: CacheType,
    pub size: u64,
    pub modified: DateTime<Local>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CacheType {
    NodeModules,
    RustTarget,
    PythonCache,
    PythonVenv,
    GradleCache,
    JavaBuild,
    CMakeBuild,
}

impl CacheType {
    pub fn as_str(&self) -> &str {
        match self {
            CacheType::NodeModules => "node_modules (Node.js)",
            CacheType::RustTarget => "target (Rust)",
            CacheType::PythonCache => "__pycache__ (Python)",
            CacheType::PythonVenv => "venv (Python)",
            CacheType::GradleCache => ".gradle (Gradle)",
            CacheType::JavaBuild => "build (Java)",
            CacheType::CMakeBuild => "build (C/CMake)",
        }
    }

    pub fn icon(&self) -> &str {
        match self {
            CacheType::NodeModules => "📦",
            CacheType::RustTarget => "🦀",
            CacheType::PythonCache => "🐍",
            CacheType::PythonVenv => "🐍",
            CacheType::GradleCache => "🔨",
            CacheType::JavaBuild => "☕",
            CacheType::CMakeBuild => "🧰",
        }
    }
}
