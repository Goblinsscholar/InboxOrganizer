use std::fs;
use std::path::{Path, PathBuf};

/// Ensure a directory exists at `path`, creating it and all parents if needed.
///
/// Returns an error if the directory cannot be created (e.g. permission denied).
pub fn ensure_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| {
        format!(
            "Failed to create directory '{}': {e}",
            path.display()
        )
    })
}

/// Move a file from `src` to `dest_dir`, preserving the original filename.
///
/// If a file with the same name already exists in `dest_dir`, automatically
/// appends a numeric suffix like ` (1)`, ` (2)`, etc., until a unique name
/// is found. Never overwrites existing files.
///
/// Returns the final destination path on success.
///
/// # Errors
///
/// Returns an error if:
/// - `src` does not exist or is not a file.
/// - `dest_dir` cannot be created.
/// - The file is locked by another process.
/// - Permission is denied.
/// - Cross-volume move fails (falls back to copy + delete).
pub fn safe_move(src: &Path, dest_dir: &Path) -> Result<PathBuf, String> {
    // Ensure source exists
    if !src.exists() {
        return Err(format!("Source file does not exist: {}", src.display()));
    }
    if !src.is_file() {
        return Err(format!("Source is not a file: {}", src.display()));
    }

    // Ensure destination directory exists
    ensure_dir(dest_dir)?;

    // Get the filename from the source
    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("Invalid filename: {}", src.display()))?;

    let dest_path = dest_dir.join(file_name);

    // If no conflict, try direct move
    if !dest_path.exists() {
        return do_move(src, &dest_path).map(|_| dest_path);
    }

    // Conflict: find a unique name with numeric suffix
    let stem = dest_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let extension = dest_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();

    for n in 1..=9999 {
        let new_name = format!("{stem} ({n}){extension}");
        let new_path = dest_dir.join(&new_name);
        if !new_path.exists() {
            return do_move(src, &new_path).map(|_| new_path);
        }
    }

    Err(format!(
        "Too many name conflicts for '{}' in '{}'",
        file_name,
        dest_dir.display()
    ))
}

/// Internal helper: attempt to move the file, with cross-volume fallback.
fn do_move(src: &Path, dest: &Path) -> Result<(), String> {
    // Try simple rename first (works on same volume)
    if let Ok(()) = fs::rename(src, dest) {
        return Ok(());
    }

    // Rename failed (likely cross-volume): fall back to copy + delete
    fs::copy(src, dest)
        .map_err(|e| format!("Failed to copy '{}' to '{}': {e}", src.display(), dest.display()))?;

    fs::remove_file(src)
        .map_err(|e| format!("Copied but failed to remove source '{}': {e}", src.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    /// Create a temporary directory for testing, run the test, then clean up.
    fn with_temp_dir(test: impl FnOnce(&Path)) {
        let counter = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tmp = std::env::temp_dir().join(format!("iot_{pid}_{timestamp}_{counter}"));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        test(&tmp);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_ensure_dir_creates() {
        with_temp_dir(|base| {
            let dir = base.join("a/b/c");
            assert!(ensure_dir(&dir).is_ok());
            assert!(dir.exists());
        });
    }

    #[test]
    fn test_safe_move_basic() {
        with_temp_dir(|base| {
            let src = base.join("test.txt");
            let mut f = File::create(&src).unwrap();
            writeln!(f, "hello").unwrap();
            drop(f);

            let dest_dir = base.join("dest");
            let result = safe_move(&src, &dest_dir);
            assert!(result.is_ok(), "move should succeed: {:?}", result.err());
            assert!(!src.exists(), "source should be gone");
            assert!(result.unwrap().exists(), "dest file should exist");
        });
    }

    #[test]
    fn test_safe_move_rename_on_conflict() {
        with_temp_dir(|base| {
            // Create source file
            let src = base.join("photo.png");
            let mut f = File::create(&src).unwrap();
            writeln!(f, "source").unwrap();
            drop(f);

            // Create an existing file with the same name
            let dest_dir = base.join("Images");
            fs::create_dir_all(&dest_dir).unwrap();
            let existing = dest_dir.join("photo.png");
            let mut f = File::create(&existing).unwrap();
            writeln!(f, "existing").unwrap();
            drop(f);

            // Move should succeed with a renamed file
            let result = safe_move(&src, &dest_dir);
            assert!(result.is_ok(), "move should succeed: {:?}", result.err());
            let dest = result.unwrap();
            assert_eq!(dest.file_name().unwrap(), "photo (1).png");
            assert!(dest.exists());
            assert!(!src.exists());

            // Contents should be from the new file
            let content = fs::read_to_string(&dest).unwrap();
            assert_eq!(content.trim(), "source");
        });
    }

    #[test]
    fn test_safe_move_nonexistent_src() {
        with_temp_dir(|base| {
            let src = base.join("nonexistent.txt");
            let dest_dir = base.join("dest");
            let result = safe_move(&src, &dest_dir);
            assert!(result.is_err());
        });
    }

    #[test]
    fn test_safe_move_multiple_conflicts() {
        with_temp_dir(|base| {
            let dest_dir = base.join("Images");
            fs::create_dir_all(&dest_dir).unwrap();

            // Create multiple conflicting files
            for i in 0..3 {
                let src = base.join(format!("photo.png"));
                let mut f = File::create(&src).unwrap();
                writeln!(f, "file {i}").unwrap();
                drop(f);

                let result = safe_move(&src, &dest_dir);
                assert!(result.is_ok());
                let dest = result.unwrap();
                let expected = if i == 0 {
                    "photo.png"
                } else {
                    &format!("photo ({i}).png")
                };
                assert_eq!(dest.file_name().unwrap(), expected);
            }
        });
    }
}
