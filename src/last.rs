//! Remembers the last host and session so bare `ussh` can come back.

use std::path::PathBuf;

fn path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".ussh").join("last"))
}

/// `(host, session)` from `~/.ussh/last`, if present and sane.
pub fn load() -> Option<(String, String)> {
    let text = std::fs::read_to_string(path()?).ok()?;
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let host = lines.next()?.to_string();
    let session = lines.next().unwrap_or("main").to_string();
    if host.is_empty() || host.starts_with('-') {
        return None;
    }
    if !crate::server::valid_name(&session) {
        return None;
    }
    Some((host, session))
}

pub fn save(host: &str, session: &str) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, format!("{host}\n{session}\n"));
}
