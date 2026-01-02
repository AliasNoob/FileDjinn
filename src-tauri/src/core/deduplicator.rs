//! Deduplication module - compares files and identifies duplicates

use std::collections::HashMap;
use crate::models::{FileEntry, ScanResult, FileStatus};

/// Primary library index - maps hash to file entry
pub struct PrimaryIndex {
    hash_map: HashMap<String, FileEntry>,
}

impl PrimaryIndex {
    pub fn new() -> Self {
        Self {
            hash_map: HashMap::new(),
        }
    }
    
    /// Build index from primary library files
    pub fn from_files(files: Vec<FileEntry>) -> Self {
        let mut index = Self::new();
        for file in files {
            if let Some(hash) = &file.hash {
                index.hash_map.insert(hash.clone(), file);
            }
        }
        index
    }
    
    /// Check if a hash exists in the primary library
    pub fn contains(&self, hash: &str) -> bool {
        self.hash_map.contains_key(hash)
    }
    
    /// Get the primary file for a hash
    pub fn get(&self, hash: &str) -> Option<&FileEntry> {
        self.hash_map.get(hash)
    }
    
    /// Get total count of files in index
    pub fn len(&self) -> usize {
        self.hash_map.len()
    }
    
    /// Check if index is empty
    pub fn is_empty(&self) -> bool {
        self.hash_map.is_empty()
    }
    
    /// Add a file to the index
    pub fn insert(&mut self, file: FileEntry) {
        if let Some(hash) = &file.hash {
            self.hash_map.insert(hash.clone(), file);
        }
    }
}

impl Default for PrimaryIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// Compare source files against primary index and classify them
pub fn classify_source_files(
    source_files: Vec<FileEntry>,
    primary_index: &PrimaryIndex,
) -> Vec<ScanResult> {
    let mut results = Vec::with_capacity(source_files.len());
    
    for file in source_files {
        let status = if let Some(hash) = &file.hash {
            if primary_index.contains(hash) {
                FileStatus::Duplicate
            } else {
                FileStatus::New
            }
        } else {
            // Files without hash are excluded
            FileStatus::Excluded
        };
        
        results.push(ScanResult {
            id: 0, // Will be assigned by database
            source_path: file.path.clone(),
            hash: file.hash.clone().unwrap_or_default(),
            size: file.size,
            category: file.category.clone(),
            status,
            destination_path: None,
            excluded: false,
        });
    }
    
    results
}

/// Get statistics about scan results
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScanStats {
    pub total_files: usize,
    pub new_files: usize,
    pub duplicate_files: usize,
    pub excluded_files: usize,
    pub total_size: u64,
    pub new_size: u64,
}

pub fn calculate_stats(results: &[ScanResult]) -> ScanStats {
    let mut stats = ScanStats {
        total_files: results.len(),
        new_files: 0,
        duplicate_files: 0,
        excluded_files: 0,
        total_size: 0,
        new_size: 0,
    };
    
    for result in results {
        stats.total_size += result.size;
        
        match result.status {
            FileStatus::New => {
                if !result.excluded {
                    stats.new_files += 1;
                    stats.new_size += result.size;
                } else {
                    stats.excluded_files += 1;
                }
            }
            FileStatus::Duplicate => {
                stats.duplicate_files += 1;
            }
            FileStatus::Excluded => {
                stats.excluded_files += 1;
            }
        }
    }
    
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use crate::models::FileCategory;

    fn make_file_entry(path: &str, hash: &str) -> FileEntry {
        FileEntry {
            path: PathBuf::from(path),
            size: 1000,
            modified: 0,
            category: FileCategory::Photo,
            hash: Some(hash.to_string()),
        }
    }

    #[test]
    fn test_primary_index() {
        let files = vec![
            make_file_entry("/primary/a.jpg", "hash1"),
            make_file_entry("/primary/b.jpg", "hash2"),
        ];
        
        let index = PrimaryIndex::from_files(files);
        
        assert!(index.contains("hash1"));
        assert!(index.contains("hash2"));
        assert!(!index.contains("hash3"));
        assert_eq!(index.len(), 2);
    }

    #[test]
    fn test_classify_new_file() {
        let primary = vec![make_file_entry("/primary/a.jpg", "hash1")];
        let index = PrimaryIndex::from_files(primary);
        
        let source = vec![make_file_entry("/source/b.jpg", "hash2")];
        let results = classify_source_files(source, &index);
        
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, FileStatus::New);
    }

    #[test]
    fn test_classify_duplicate_file() {
        let primary = vec![make_file_entry("/primary/a.jpg", "hash1")];
        let index = PrimaryIndex::from_files(primary);
        
        let source = vec![make_file_entry("/source/copy.jpg", "hash1")];
        let results = classify_source_files(source, &index);
        
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, FileStatus::Duplicate);
    }
}
