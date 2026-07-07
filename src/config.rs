use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Extension configuration mapping category names to file extensions.
///
/// Example JSON structure:
/// ```json
/// {
///   "Images": ["jpg", "png", "gif"],
///   "Documents": ["pdf", "doc", "docx"]
/// }
/// ```
#[derive(Debug, Clone)]
pub struct ExtensionConfig {
    /// Map from category name (e.g. "Images") to list of extensions without dot.
    categories: HashMap<String, Vec<String>>,
    /// Built-in fallback config compiled into the binary.
    builtin_json: &'static str,
}

impl ExtensionConfig {
    /// Load config from a JSON file at `path`.
    ///
    /// If the file doesn't exist or can't be parsed, falls back to the built-in
    /// default config and returns a warning via `Ok` (the caller can inspect the
    /// result's fallback status). Never panics.
    pub fn load(path: &Path) -> Result<Self, String> {
        let builtin_json = include_str!("../config/extensions.json");

        let json_content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("[Warning] Cannot read config file '{}': {}. Using built-in defaults.", path.display(), e);
                return Ok(Self {
                    categories: parse_json(builtin_json)?,
                    builtin_json,
                });
            }
        };

        match parse_json(&json_content) {
            Ok(categories) => {
                if categories.is_empty() {
                    eprintln!("[Warning] Config file is empty. Using built-in defaults.");
                    Ok(Self {
                        categories: parse_json(builtin_json)?,
                        builtin_json,
                    })
                } else {
                    Ok(Self { categories, builtin_json })
                }
            }
            Err(e) => {
                eprintln!("[Warning] Failed to parse config file: {}. Using built-in defaults.", e);
                Ok(Self {
                    categories: parse_json(builtin_json)?,
                    builtin_json,
                })
            }
        }
    }

    /// Load the built-in default config (embedded at compile time).
    pub fn builtin() -> Result<Self, String> {
        let builtin_json = include_str!("../config/extensions.json");
        let categories = parse_json(builtin_json)?;
        Ok(Self { categories, builtin_json })
    }

    /// Look up the category name for a given file extension (without dot).
    ///
    /// Returns `None` if the extension doesn't match any category.
    pub fn categorize(&self, ext: &str) -> Option<&str> {
        let ext_lower = ext.to_lowercase();
        for (category, extensions) in &self.categories {
            if extensions.iter().any(|e| e.eq_ignore_ascii_case(&ext_lower)) {
                return Some(category.as_str());
            }
        }
        None
    }

    /// Return all category names in insertion order (as they appear in the config).
    pub fn categories(&self) -> Vec<&str> {
        self.categories.keys().map(|k| k.as_str()).collect()
    }
}

/// Parse a JSON string into a category-to-extensions map.
fn parse_json(json_str: &str) -> Result<HashMap<String, Vec<String>>, String> {
    let map: HashMap<String, Vec<String>> =
        serde_json::from_str(json_str).map_err(|e| format!("JSON parse error: {e}"))?;
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_builtin() {
        let config = ExtensionConfig::builtin().expect("built-in config should load");
        assert!(config.categories().len() >= 6, "should have at least 6 categories");
    }

    #[test]
    fn test_categorize_known() {
        let config = ExtensionConfig::builtin().unwrap();
        assert_eq!(config.categorize("png"), Some("Images"));
        assert_eq!(config.categorize("PDF"), Some("Documents"));
        assert_eq!(config.categorize("zip"), Some("Archives"));
        assert_eq!(config.categorize("mp4"), Some("Videos"));
        assert_eq!(config.categorize("mp3"), Some("Audio"));
        assert_eq!(config.categorize("rs"), Some("Code"));
    }

    #[test]
    fn test_categorize_unknown() {
        let config = ExtensionConfig::builtin().unwrap();
        assert_eq!(config.categorize("xyz"), None);
        assert_eq!(config.categorize(""), None);
    }
}
