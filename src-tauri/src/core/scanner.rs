//! File scanner module - recursive directory traversal

use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};
use crate::config::Settings;
use crate::models::FileEntry;
use crate::core::categorizer::categorize_file;

/// Check if entry is a symbolic link (to skip)
fn is_symlink(entry: &DirEntry) -> bool {
    entry.path_is_symlink()
}

/// Check if file should be included based on filter mode
fn should_include_file(path: &Path, settings: &Settings) -> bool {
    if settings.filter_mode == "all" {
        return true;
    }
    
    // Mode A: Known file types only
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    
    settings.known_extensions.contains(&extension)
}

/// Scan a directory recursively and return all matching files
pub fn scan_directory(
    root: &Path,
    settings: &Settings,
    progress_callback: Option<&dyn Fn(usize, &Path)>,
) -> Result<Vec<FileEntry>, String> {
    if !root.exists() {
        return Err(format!("Directory does not exist: {}", root.display()));
    }
    
    if !root.is_dir() {
        return Err(format!("Path is not a directory: {}", root.display()));
    }
    
    let mut files = Vec::new();
    let mut count = 0;
    
    for entry in WalkDir::new(root)
        .follow_links(false) // Skip symbolic links
        .into_iter()
        .filter_entry(|e| !is_symlink(e))
    {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                eprintln!("Error accessing entry: {}", err);
                continue;
            }
        };
        
        // Skip directories
        if entry.file_type().is_dir() {
            continue;
        }
        
        let path = entry.path();
        
        // Apply filter mode
        if !should_include_file(path, settings) {
            continue;
        }
        
        // Get file metadata
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(err) => {
                eprintln!("Error reading metadata for {}: {}", path.display(), err);
                continue;
            }
        };
        
        let size = metadata.len();
        let modified = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        
        let category = categorize_file(path, settings);
        
        files.push(FileEntry {
            path: path.to_path_buf(),
            size,
            modified,
            category,
            hash: None,
        });
        
        count += 1;
        if let Some(cb) = progress_callback {
            cb(count, path);
        }
    }
    
    Ok(files)
}

/// Validate folder configuration per spec requirements
pub fn validate_folder_config(
    primary: &Path,
    sources: &[PathBuf],
) -> Result<(), String> {
    // Primary folder must exist
    if !primary.exists() {
        return Err(format!("Primary folder does not exist: {}", primary.display()));
    }
    
    if !primary.is_dir() {
        return Err(format!("Primary path is not a directory: {}", primary.display()));
    }
    
    // At least one source folder required
    if sources.is_empty() {
        return Err("At least one source folder must be selected".to_string());
    }
    
    let primary_canonical = primary.canonicalize()
        .map_err(|e| format!("Cannot resolve primary path: {}", e))?;
    
    for source in sources {
        // Source must exist
        if !source.exists() {
            return Err(format!("Source folder does not exist: {}", source.display()));
        }
        
        if !source.is_dir() {
            return Err(format!("Source path is not a directory: {}", source.display()));
        }
        
        let source_canonical = source.canonicalize()
            .map_err(|e| format!("Cannot resolve source path: {}", e))?;
        
        // Primary must not be inside any source
        if primary_canonical.starts_with(&source_canonical) {
            return Err(format!(
                "Primary folder cannot be inside source folder: {}",
                source.display()
            ));
        }
        
        // Source must not be inside primary
        if source_canonical.starts_with(&primary_canonical) {
            return Err(format!(
                "Source folder cannot be inside primary folder: {}",
                source.display()
            ));
        }
    }
    
    // Check for duplicate sources
    let mut seen = std::collections::HashSet::new();
    for source in sources {
        let canonical = source.canonicalize()
            .map_err(|e| format!("Cannot resolve source path: {}", e))?;
        if !seen.insert(canonical.clone()) {
            return Err(format!("Duplicate source folder: {}", source.display()));
        }
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_validate_folder_config_valid() {
        let temp = tempdir().unwrap();
        let primary = temp.path().join("primary");
        let source = temp.path().join("source");
        fs::create_dir(&primary).unwrap();
        fs::create_dir(&source).unwrap();
        
        assert!(validate_folder_config(&primary, &[source]).is_ok());
    }

    #[test]
    fn test_validate_folder_config_primary_inside_source() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let primary = source.join("primary");
        fs::create_dir_all(&primary).unwrap();
        
        assert!(validate_folder_config(&primary, &[source]).is_err());
    }
}
