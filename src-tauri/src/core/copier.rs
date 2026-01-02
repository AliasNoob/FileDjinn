//! File copier module - handles copying files to destination

use std::fs;
use std::path::{Path, PathBuf};
use chrono::{DateTime, Utc, Datelike, NaiveDateTime};
use crate::models::{ScanResult, FileCategory, CopyResult, CopyStatus};
use crate::core::categorizer::{category_folder_name, is_media_category};

/// Extract date from EXIF metadata for media files
fn extract_exif_date(path: &Path) -> Option<DateTime<Utc>> {
    let file = std::fs::File::open(path).ok()?;
    let mut bufreader = std::io::BufReader::new(file);
    let exif_reader = exif::Reader::new();
    let exif_data = exif_reader.read_from_container(&mut bufreader).ok()?;
    
    // Try DateTimeOriginal first, then DateTime
    let datetime_field = exif_data
        .get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY)
        .or_else(|| exif_data.get_field(exif::Tag::DateTime, exif::In::PRIMARY))?;
    
    if let exif::Value::Ascii(ref vec) = datetime_field.value {
        if let Some(bytes) = vec.first() {
            let datetime_str = std::str::from_utf8(bytes).ok()?;
            // EXIF format: "YYYY:MM:DD HH:MM:SS"
            let naive = NaiveDateTime::parse_from_str(datetime_str, "%Y:%m:%d %H:%M:%S").ok()?;
            return Some(DateTime::from_naive_utc_and_offset(naive, Utc));
        }
    }
    
    None
}

/// Get date for file organization
fn get_file_date(path: &Path, category: &FileCategory) -> DateTime<Utc> {
    // Priority 1: EXIF metadata for media files
    if is_media_category(category) {
        if let Some(date) = extract_exif_date(path) {
            return date;
        }
    }
    
    // Priority 2: File modified timestamp
    if let Ok(metadata) = fs::metadata(path) {
        if let Ok(modified) = metadata.modified() {
            return DateTime::from(modified);
        }
    }
    
    // Priority 3: Current date as fallback
    Utc::now()
}

/// Generate destination path for a file
pub fn generate_destination_path(
    primary_folder: &Path,
    source_path: &Path,
    category: &FileCategory,
) -> PathBuf {
    let date = get_file_date(source_path, category);
    let year = date.year().to_string();
    let date_folder = date.format("%Y-%m-%d").to_string();
    
    let folder_name = category_folder_name(category);
    let file_name = source_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    
    // Build destination path based on category
    let dest = if is_media_category(category) {
        // Media files: Primary/Photos/YYYY/YYYY-MM-DD/ or Primary/Videos/YYYY/YYYY-MM-DD/
        primary_folder
            .join(folder_name)
            .join(&year)
            .join(&date_folder)
            .join(file_name)
    } else {
        // Documents, Code, Other: Primary/Category/YYYY/
        primary_folder
            .join(folder_name)
            .join(&year)
            .join(file_name)
    };
    
    dest
}

/// Handle naming collision by appending hash suffix
pub fn resolve_collision(dest_path: &Path, hash: &str) -> PathBuf {
    let stem = dest_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let extension = dest_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    
    // Use first 8 characters of hash as suffix
    let hash_suffix = &hash[..8.min(hash.len())];
    let new_name = if extension.is_empty() {
        format!("{}_{}", stem, hash_suffix)
    } else {
        format!("{}_{}.{}", stem, hash_suffix, extension)
    };
    
    dest_path.with_file_name(new_name)
}

/// Check if destination path exists and resolve collision if needed
pub fn ensure_unique_destination(dest_path: &Path, hash: &str) -> PathBuf {
    if dest_path.exists() {
        resolve_collision(dest_path, hash)
    } else {
        dest_path.to_path_buf()
    }
}

/// Copy a single file to destination
pub fn copy_file(
    source: &Path,
    destination: &Path,
    hash: &str,
) -> CopyResult {
    // Ensure destination directory exists
    if let Some(parent) = destination.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return CopyResult {
                source_path: source.to_path_buf(),
                destination_path: destination.to_path_buf(),
                hash: hash.to_string(),
                status: CopyStatus::Failed,
                error_message: Some(format!("Failed to create directory: {}", e)),
            };
        }
    }
    
    // Resolve collision if file already exists
    let final_dest = ensure_unique_destination(destination, hash);
    
    // Never overwrite existing files
    if final_dest.exists() {
        return CopyResult {
            source_path: source.to_path_buf(),
            destination_path: final_dest,
            hash: hash.to_string(),
            status: CopyStatus::Skipped,
            error_message: Some("Destination file already exists".to_string()),
        };
    }
    
    // Perform the copy
    match fs::copy(source, &final_dest) {
        Ok(_) => CopyResult {
            source_path: source.to_path_buf(),
            destination_path: final_dest,
            hash: hash.to_string(),
            status: CopyStatus::Copied,
            error_message: None,
        },
        Err(e) => CopyResult {
            source_path: source.to_path_buf(),
            destination_path: final_dest,
            hash: hash.to_string(),
            status: CopyStatus::Failed,
            error_message: Some(format!("Copy failed: {}", e)),
        },
    }
}

/// Execute copy operations for approved files
pub fn execute_copy_operations<F>(
    files: &[ScanResult],
    primary_folder: &Path,
    progress_callback: F,
) -> Vec<CopyResult>
where
    F: Fn(usize, usize, &Path),
{
    let approved: Vec<_> = files
        .iter()
        .filter(|f| !f.excluded && matches!(f.status, crate::models::FileStatus::New))
        .collect();
    
    let total = approved.len();
    let mut results = Vec::with_capacity(total);
    
    for (idx, file) in approved.iter().enumerate() {
        progress_callback(idx + 1, total, &file.source_path);
        
        let dest_path = file
            .destination_path
            .clone()
            .unwrap_or_else(|| generate_destination_path(primary_folder, &file.source_path, &file.category));
        
        let result = copy_file(&file.source_path, &dest_path, &file.hash);
        results.push(result);
    }
    
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::io::Write;

    #[test]
    fn test_generate_destination_path_photo() {
        let primary = Path::new("/primary");
        let source = Path::new("/source/vacation/IMG_001.jpg");
        let category = FileCategory::Photo;
        
        let dest = generate_destination_path(primary, source, &category);
        
        // Should be under Photos folder
        assert!(dest.to_string_lossy().contains("Photos"));
        assert!(dest.to_string_lossy().contains("IMG_001.jpg"));
    }

    #[test]
    fn test_generate_destination_path_document() {
        let primary = Path::new("/primary");
        let source = Path::new("/source/docs/report.pdf");
        let category = FileCategory::Document;
        
        let dest = generate_destination_path(primary, source, &category);
        
        assert!(dest.to_string_lossy().contains("Documents"));
        assert!(dest.to_string_lossy().contains("report.pdf"));
    }

    #[test]
    fn test_resolve_collision() {
        let path = Path::new("/dest/file.jpg");
        let hash = "abc123def456";
        
        let resolved = resolve_collision(path, hash);
        
        assert!(resolved.to_string_lossy().contains("file_abc123de.jpg"));
    }

    #[test]
    fn test_copy_file_success() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source.txt");
        let dest = temp.path().join("dest.txt");
        
        let mut file = fs::File::create(&source).unwrap();
        file.write_all(b"test content").unwrap();
        
        let result = copy_file(&source, &dest, "testhash");
        
        assert_eq!(result.status, CopyStatus::Copied);
        assert!(dest.exists());
    }
}
