//! tidy — a tiny file organizer, and a first Rust project.
//!
//! It sorts the files in a folder into subfolders named after
//! their extension: `photo.png` goes to `png/`, `notes.pdf`
//! goes to `pdf/`, files with no extension go to `misc/`.
//! Hidden files and subfolders are left alone.
//!
//! Usage:
//!   cargo run -- --dry-run            (preview on the current folder, moves nothing)
//!   cargo run -- ~/Downloads --dry-run
//!   cargo run -- ~/Downloads          (actually sorts the folder)
//!
//! Rust ideas this shows off:
//! - `Result` + `?` for error handling (no exceptions, no nulls)
//! - `PathBuf` / `Path` for safe cross-platform file paths
//! - `match` and `Option` instead of if/else chains

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    // `--dry-run` anywhere in the args means "preview only".
    let dry_run = args.iter().any(|a| a == "--dry-run");

    // First non-flag argument is the folder; default is the current one.
    let folder = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .map(|s| s.as_str())
        .unwrap_or(".");
    let folder = Path::new(folder);

    println!(
        "Tidying {}{}",
        folder.display(),
        if dry_run { "  (dry run — nothing will move)" } else { "" }
    );

    let mut moved = 0;
    let mut skipped = 0;

    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();

        // Only top-level files; skip subfolders.
        if !entry.file_type()?.is_file() {
            skipped += 1;
            continue;
        }

        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => {
                skipped += 1;
                continue;
            }
        };

        // Skip hidden files like `.gitignore`.
        if name.starts_with('.') {
            skipped += 1;
            continue;
        }

        // `photo.PNG` -> `png`; no extension -> `misc`.
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_else(|| "misc".to_string());

        let dest_dir = folder.join(&ext);
        let mut dest = dest_dir.join(name);

        // Never overwrite: `notes (1).pdf`, `notes (2).pdf`, ...
        if dest.exists() {
            dest = free_name(&dest_dir, name);
        }

        if dry_run {
            println!("  would move: {} -> {}", name, dest.display());
        } else {
            fs::create_dir_all(&dest_dir)?;
            fs::rename(&path, &dest)?;
            println!("  moved: {} -> {}", name, dest.display());
        }
        moved += 1;
    }

    println!(
        "Done: {} file{} {} · {} skipped",
        moved,
        if moved == 1 { "" } else { "s" },
        if dry_run { "would move" } else { "moved" },
        skipped
    );
    Ok(())
}

/// If `dir/name` is taken, return the first free `dir/name (1)`,
/// `dir/name (2)`, ... instead of overwriting.
fn free_name(dir: &Path, name: &str) -> PathBuf {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    let ext = Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let mut i = 1;
    loop {
        let candidate = if ext.is_empty() {
            dir.join(format!("{} ({})", stem, i))
        } else {
            dir.join(format!("{} ({}).{}", stem, i, ext))
        };
        if !candidate.exists() {
            return candidate;
        }
        i += 1;
    }
}
