use std::path::Path;

pub fn format_path_for_display(path: &Path) -> String {
    let abs = absolute_path(path);
    let display_path = normalize_display_path(&abs);
    if prefers_plain_urls() {
        return path_to_file_url(&display_path);
    }
    if supports_hyperlinks() {
        let text = display_path.clone();
        let url = path_to_file_url(&display_path);
        format!("\x1b]8;;{}\x1b\\{}\x1b]8;;\x1b\\", url, text)
    } else {
        display_path
    }
}

pub fn supports_hyperlinks() -> bool {
    std::env::var_os("WT_SESSION").is_some()
        || std::env::var_os("VSCODE_PID").is_some()
        || std::env::var_os("TERM_PROGRAM").is_some()
        || std::env::var_os("WEZTERM_EXECUTABLE").is_some()
}

fn prefers_plain_urls() -> bool {
    std::env::var_os("WT_SESSION").is_some()
        || std::env::var_os("TERM_PROGRAM").map(|v| v == "Windows_Terminal").unwrap_or(false)
}

fn absolute_path(path: &Path) -> std::path::PathBuf {
    if let Ok(abs) = path.canonicalize() {
        return abs;
    }
    if path.is_absolute() {
        return path.to_path_buf();
    }
    std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(path)
}

fn normalize_display_path(path: &Path) -> String {
    let mut s = path.to_string_lossy().to_string();
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        s = stripped.to_string();
    }
    if let Some(stripped) = s.strip_prefix(r"UNC\") {
        s = format!("\\\\{}", stripped);
    }
    s
}

fn path_to_file_url(display_path: &str) -> String {
    let mut s = display_path.replace('\\', "/");

    if s.len() >= 2 && s.as_bytes()[1] == b':' && !s.starts_with('/') {
        s = format!("/{}", s);
    }

    let s = s.replace(' ', "%20").replace('#', "%23");
    format!("file://{}", s)
}
