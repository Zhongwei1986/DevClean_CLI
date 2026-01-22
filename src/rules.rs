use crate::types::CacheType;
use std::path::Path;

pub struct Rule {
    pub dir_name: &'static str,
    pub cache_type: CacheType,
    pub marker_files: &'static [&'static str],
}

pub static RULES: &[Rule] = &[
    Rule {
        dir_name: "node_modules",
        cache_type: CacheType::NodeModules,
        marker_files: &["package.json"],
    },
    Rule {
        dir_name: "target",
        cache_type: CacheType::RustTarget,
        marker_files: &["Cargo.toml"],
    },
    Rule {
        dir_name: "__pycache__",
        cache_type: CacheType::PythonCache,
        marker_files: &["setup.py", "pyproject.toml", "__init__.py"],
    },
    Rule {
        dir_name: ".venv",
        cache_type: CacheType::PythonVenv,
        marker_files: &["pyvenv.cfg"],
    },
    Rule {
        dir_name: "venv",
        cache_type: CacheType::PythonVenv,
        marker_files: &["pyvenv.cfg", "bin/python", "Scripts/python.exe"],
    },
    Rule {
        dir_name: ".gradle",
        cache_type: CacheType::GradleCache,
        marker_files: &["build.gradle", "settings.gradle"],
    },
    Rule {
        dir_name: "build",
        cache_type: CacheType::JavaBuild,
        marker_files: &["build.gradle", "pom.xml"],
    },
    Rule {
        dir_name: "build",
        cache_type: CacheType::CMakeBuild,
        marker_files: &["CMakeLists.txt"],
    },
    Rule {
        dir_name: "cmake-build-debug",
        cache_type: CacheType::CMakeBuild,
        marker_files: &["CMakeLists.txt"],
    },
    Rule {
        dir_name: "cmake-build-release",
        cache_type: CacheType::CMakeBuild,
        marker_files: &["CMakeLists.txt"],
    },
];

pub fn is_cache_directory(dir_name: &str, parent_path: &Path) -> Option<CacheType> {
    for rule in RULES {
        if dir_name == rule.dir_name {
            // Check if marker files exist in parent directory
            if has_marker_file(parent_path, &rule.marker_files) {
                return Some(rule.cache_type.clone());
            }
        }
    }
    None
}

fn has_marker_file(parent_path: &Path, marker_files: &[&str]) -> bool {
    marker_files.iter().any(|marker| {
        parent_path.join(marker).exists()
    })
}
