use crate::config::ExtensionConfig;

/// Represents the category a file belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Category {
    Images,
    Documents,
    Videos,
    Archives,
    Audio,
    Code,
    /// Catch-all for file types not matching any defined category.
    Others(String),
}

impl Category {
    /// Return the directory name for this category (e.g. "Images", "Others").
    pub fn dir_name(&self) -> &str {
        match self {
            Category::Images => "Images",
            Category::Documents => "Documents",
            Category::Videos => "Videos",
            Category::Archives => "Archives",
            Category::Audio => "Audio",
            Category::Code => "Code",
            Category::Others(name) => name.as_str(),
        }
    }
}

/// Classify a file by its extension using the given configuration.
///
/// Returns the appropriate `Category`. Unknown extensions go to `Others`.
/// Files with no extension are also classified as `Others`.
///
/// # Examples
///
/// ```ignore
/// let config = ExtensionConfig::builtin().unwrap();
/// assert_eq!(classify("photo.png", &config), Category::Images);
/// assert_eq!(classify("unknown.xyz", &config), Category::Others("Others".to_string()));
/// ```
pub fn classify(filename: &str, config: &ExtensionConfig) -> Category {
    let path = std::path::Path::new(filename);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    if ext.is_empty() {
        return Category::Others("Others".to_string());
    }

    match config.categorize(ext) {
        Some("Images") => Category::Images,
        Some("Documents") => Category::Documents,
        Some("Videos") => Category::Videos,
        Some("Archives") => Category::Archives,
        Some("Audio") => Category::Audio,
        Some("Code") => Category::Code,
        Some(other) => Category::Others(other.to_string()),
        None => Category::Others("Others".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ExtensionConfig;

    fn test_config() -> ExtensionConfig {
        ExtensionConfig::builtin().unwrap()
    }

    #[test]
    fn test_classify_images() {
        let config = test_config();
        assert_eq!(classify("photo.png", &config), Category::Images);
        assert_eq!(classify("photo.jpg", &config), Category::Images);
        assert_eq!(classify("photo.JPEG", &config), Category::Images);
        assert_eq!(classify("photo.gif", &config), Category::Images);
    }

    #[test]
    fn test_classify_documents() {
        let config = test_config();
        assert_eq!(classify("paper.pdf", &config), Category::Documents);
        assert_eq!(classify("notes.docx", &config), Category::Documents);
        assert_eq!(classify("spreadsheet.xlsx", &config), Category::Documents);
    }

    #[test]
    fn test_classify_archives() {
        let config = test_config();
        assert_eq!(classify("archive.zip", &config), Category::Archives);
        assert_eq!(classify("backup.rar", &config), Category::Archives);
        assert_eq!(classify("data.tar.gz", &config), Category::Archives);
    }

    #[test]
    fn test_classify_code() {
        let config = test_config();
        assert_eq!(classify("main.rs", &config), Category::Code);
        assert_eq!(classify("script.py", &config), Category::Code);
        assert_eq!(classify("index.html", &config), Category::Code);
    }

    #[test]
    fn test_classify_unknown() {
        let config = test_config();
        assert_eq!(classify("file.xyz", &config), Category::Others("Others".to_string()));
    }

    #[test]
    fn test_classify_no_extension() {
        let config = test_config();
        assert_eq!(classify("Makefile", &config), Category::Others("Others".to_string()));
    }

    #[test]
    fn test_category_dir_name() {
        assert_eq!(Category::Images.dir_name(), "Images");
        assert_eq!(Category::Others("Others".to_string()).dir_name(), "Others");
    }
}
