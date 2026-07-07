use std::path::Path;

use crate::classifier::{self};
use crate::config::ExtensionConfig;
use crate::utils;

/// Result of organizing a directory.
#[derive(Debug, Default)]
pub struct OrganizeResult {
    /// Number of files successfully moved.
    pub success: u32,
    /// Vector of (filename, error_message) for each failed file.
    pub failures: Vec<(String, String)>,
    /// Number of files skipped (non-file entries like directories).
    pub skipped: u32,
}

impl OrganizeResult {
    /// Total number of files that were attempted (success + failures).
    pub fn total_attempted(&self) -> u32 {
        self.success + self.failures.len() as u32
    }
}

/// Callback invoked for each file that is successfully moved.
pub type MoveCallback = dyn Fn(&str, &str);

/// Organize files in a directory by classifying and moving them into subdirectories.
///
/// Only processes the first level of files (no recursion). For each file:
/// 1. Classify by extension using the given config.
/// 2. Create the target category subdirectory if needed.
/// 3. Move the file with safe rename on conflict.
///
/// If a file cannot be processed, the error is recorded and processing continues
/// with the next file. The function never panics.
///
/// `on_move` is an optional callback invoked as `on_move(filename, category_name)`
/// for each successful move.
pub fn organize_directory(
    root: &Path,
    config: &ExtensionConfig,
    on_move: Option<&MoveCallback>,
) -> OrganizeResult {
    let mut result = OrganizeResult::default();

    // Read the directory entries
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) => {
            result
                .failures
                .push((root.display().to_string(), format!("Cannot read directory: {e}")));
            return result;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                result.failures.push((
                    "(unknown)".to_string(),
                    format!("Cannot access directory entry: {e}"),
                ));
                continue;
            }
        };

        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(e) => {
                result.failures.push((
                    entry
                        .file_name()
                        .to_string_lossy()
                        .into_owned(),
                    format!("Cannot determine file type: {e}"),
                ));
                continue;
            }
        };

        // Skip directories (non-recursive)
        if file_type.is_dir() {
            result.skipped += 1;
            continue;
        }

        // Skip symlinks (treat as non-files for safety)
        if file_type.is_symlink() {
            result.skipped += 1;
            continue;
        }

        let file_name = entry.file_name();
        let file_name_str = file_name.to_string_lossy().into_owned();
        let src_path = entry.path();

        // Classify the file
        let category = classifier::classify(&file_name_str, config);
        let dir_name = category.dir_name();
        let dest_dir = root.join(dir_name);

        // Move the file
        match utils::safe_move(&src_path, &dest_dir) {
            Ok(dest_path) => {
                result.success += 1;
                if let Some(cb) = on_move {
                    cb(&file_name_str, dir_name);
                }
                // Silence unused variable warning
                let _ = dest_path;
            }
            Err(e) => {
                result.failures.push((file_name_str, e));
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn with_temp_dir(test: impl FnOnce(&Path)) {
        let counter = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tmp = std::env::temp_dir().join(format!("iot_o_{pid}_{timestamp}_{counter}"));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        test(&tmp);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_organize_basic() {
        with_temp_dir(|base| {
            // Create test files
            let files = [
                ("photo.png", "Images"),
                ("paper.pdf", "Documents"),
                ("video.mp4", "Videos"),
                ("archive.zip", "Archives"),
                ("song.mp3", "Audio"),
                ("main.rs", "Code"),
                ("unknown.xyz", "Others"),
            ];

            for (name, _) in &files {
                let mut f = File::create(base.join(name)).unwrap();
                writeln!(f, "content").unwrap();
            }

            let config = ExtensionConfig::builtin().unwrap();
            let result = organize_directory(base, &config, None);

            assert_eq!(result.success, 7, "all 7 files should be moved");
            assert_eq!(result.failures.len(), 0, "no failures");
            assert_eq!(result.skipped, 0, "no dirs skipped");

            // Verify files ended up in correct directories
            for (name, category) in &files {
                let dest = base.join(category).join(name);
                assert!(dest.exists(), "{name} should be in {category}");
            }
        });
    }

    #[test]
    fn test_organize_empty_directory() {
        with_temp_dir(|base| {
            let config = ExtensionConfig::builtin().unwrap();
            let result = organize_directory(base, &config, None);
            assert_eq!(result.success, 0);
            assert_eq!(result.failures.len(), 0);
        });
    }

    #[test]
    fn test_organize_skips_directories() {
        with_temp_dir(|base| {
            // Create a subdirectory and a file
            fs::create_dir_all(base.join("ExistingDir")).unwrap();
            let mut f = File::create(base.join("file.txt")).unwrap();
            writeln!(f, "content").unwrap();

            let config = ExtensionConfig::builtin().unwrap();
            let result = organize_directory(base, &config, None);

            assert_eq!(result.success, 1);
            assert_eq!(result.skipped, 1, "should skip the subdirectory");
        });
    }

    #[test]
    fn test_organize_with_callback() {
        with_temp_dir(|base| {
            let mut f = File::create(base.join("test.png")).unwrap();
            writeln!(f, "content").unwrap();

            use std::sync::{Arc, Mutex};
            let moved = Arc::new(Mutex::new(Vec::new()));
            let moved_clone = Arc::clone(&moved);
            let config = ExtensionConfig::builtin().unwrap();

            let callback = move |filename: &str, category: &str| {
                moved_clone.lock().unwrap().push((filename.to_string(), category.to_string()));
            };

            let _result = organize_directory(base, &config, Some(&callback));

            let moves = moved.lock().unwrap();
            assert_eq!(moves.len(), 1);
            assert_eq!(moves[0].0, "test.png");
            assert_eq!(moves[0].1, "Images");
        });
    }

    #[test]
    fn test_organize_nonexistent_path() {
        let bad_path = Path::new(r"C:\this_path_does_not_exist_abcxyz");
        let config = ExtensionConfig::builtin().unwrap();
        let result = organize_directory(bad_path, &config, None);
        assert_eq!(result.success, 0);
        assert!(result.failures.len() >= 1);
    }
}
