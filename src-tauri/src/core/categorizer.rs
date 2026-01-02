//! File categorizer module - determines file type categories

use std::path::Path;
use crate::config::Settings;
use crate::models::FileCategory;

/// Categorize a file based on its extension
pub fn categorize_file(path: &Path, settings: &Settings) -> FileCategory {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    
    if settings.photo_extensions.contains(&extension) {
        FileCategory::Photo
    } else if settings.raw_photo_extensions.contains(&extension) {
        FileCategory::RawPhoto
    } else if settings.video_extensions.contains(&extension) {
        FileCategory::Video
    } else if settings.document_extensions.contains(&extension) {
        FileCategory::Document
    } else if settings.code_extensions.contains(&extension) {
        FileCategory::Code
    } else {
        FileCategory::Other
    }
}

/// Get the destination folder name for a category
pub fn category_folder_name(category: &FileCategory) -> &'static str {
    match category {
        FileCategory::Photo => "Photos",
        FileCategory::RawPhoto => "Photos", // RAW photos go with regular photos
        FileCategory::Video => "Videos",
        FileCategory::Document => "Documents",
        FileCategory::Code => "Code",
        FileCategory::Other => "OtherFiles",
    }
}

/// Check if a category is media (photos or videos)
pub fn is_media_category(category: &FileCategory) -> bool {
    matches!(
        category,
        FileCategory::Photo | FileCategory::RawPhoto | FileCategory::Video
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_settings() -> Settings {
        Settings::default()
    }

    #[test]
    fn test_categorize_photo() {
        let settings = test_settings();
        let path = Path::new("/test/image.jpg");
        assert_eq!(categorize_file(path, &settings), FileCategory::Photo);
    }

    #[test]
    fn test_categorize_raw() {
        let settings = test_settings();
        let path = Path::new("/test/image.cr2");
        assert_eq!(categorize_file(path, &settings), FileCategory::RawPhoto);
    }

    #[test]
    fn test_categorize_video() {
        let settings = test_settings();
        let path = Path::new("/test/video.mp4");
        assert_eq!(categorize_file(path, &settings), FileCategory::Video);
    }

    #[test]
    fn test_categorize_document() {
        let settings = test_settings();
        let path = Path::new("/test/document.pdf");
        assert_eq!(categorize_file(path, &settings), FileCategory::Document);
    }

    #[test]
    fn test_categorize_code() {
        let settings = test_settings();
        let path = Path::new("/test/script.py");
        assert_eq!(categorize_file(path, &settings), FileCategory::Code);
    }

    #[test]
    fn test_categorize_unknown() {
        let settings = test_settings();
        let path = Path::new("/test/file.xyz");
        assert_eq!(categorize_file(path, &settings), FileCategory::Other);
    }
}
