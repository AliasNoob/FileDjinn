//! File hashing module - BLAKE3 and SHA-256 implementations

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use blake3::Hasher as Blake3Hasher;
use sha2::{Sha256, Digest};
use rayon::prelude::*;
use crate::models::FileEntry;

const BUFFER_SIZE: usize = 1024 * 1024; // 1MB buffer

/// Hash algorithm selection
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HashAlgorithm {
    Blake3,
    Sha256,
}

impl Default for HashAlgorithm {
    fn default() -> Self {
        HashAlgorithm::Blake3
    }
}

impl From<&str> for HashAlgorithm {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "sha256" | "sha-256" => HashAlgorithm::Sha256,
            _ => HashAlgorithm::Blake3,
        }
    }
}

/// Compute hash of a file using BLAKE3
pub fn hash_file_blake3(path: &Path) -> Result<String, String> {
    let file = File::open(path)
        .map_err(|e| format!("Failed to open file {}: {}", path.display(), e))?;
    
    let mut reader = BufReader::with_capacity(BUFFER_SIZE, file);
    let mut hasher = Blake3Hasher::new();
    let mut buffer = vec![0u8; BUFFER_SIZE];
    
    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .map_err(|e| format!("Failed to read file {}: {}", path.display(), e))?;
        
        if bytes_read == 0 {
            break;
        }
        
        hasher.update(&buffer[..bytes_read]);
    }
    
    Ok(hasher.finalize().to_hex().to_string())
}

/// Compute hash of a file using SHA-256
pub fn hash_file_sha256(path: &Path) -> Result<String, String> {
    let file = File::open(path)
        .map_err(|e| format!("Failed to open file {}: {}", path.display(), e))?;
    
    let mut reader = BufReader::with_capacity(BUFFER_SIZE, file);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; BUFFER_SIZE];
    
    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .map_err(|e| format!("Failed to read file {}: {}", path.display(), e))?;
        
        if bytes_read == 0 {
            break;
        }
        
        hasher.update(&buffer[..bytes_read]);
    }
    
    Ok(format!("{:x}", hasher.finalize()))
}

/// Compute hash of a file using the specified algorithm
pub fn hash_file(path: &Path, algorithm: HashAlgorithm) -> Result<String, String> {
    match algorithm {
        HashAlgorithm::Blake3 => hash_file_blake3(path),
        HashAlgorithm::Sha256 => hash_file_sha256(path),
    }
}

/// Hash multiple files in parallel using Rayon
/// Returns a vector of (index, hash_result) tuples
pub fn hash_files_parallel(
    files: &mut [FileEntry],
    algorithm: HashAlgorithm,
    max_threads: Option<usize>,
) -> Vec<(usize, Result<String, String>)> {
    // Configure thread pool if specified
    if let Some(threads) = max_threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build_global()
            .ok(); // Ignore error if already initialized
    }
    
    files
        .par_iter()
        .enumerate()
        .map(|(idx, file)| {
            let hash_result = hash_file(&file.path, algorithm);
            (idx, hash_result)
        })
        .collect()
}

/// Hash files with progress callback (single-threaded for progress tracking)
pub fn hash_files_with_progress<F>(
    files: &mut Vec<FileEntry>,
    algorithm: HashAlgorithm,
    progress_callback: F,
) -> Result<(), String>
where
    F: Fn(usize, usize, &Path),
{
    let total = files.len();
    
    for (idx, file) in files.iter_mut().enumerate() {
        progress_callback(idx + 1, total, &file.path);
        
        match hash_file(&file.path, algorithm) {
            Ok(hash) => file.hash = Some(hash),
            Err(e) => {
                eprintln!("Error hashing {}: {}", file.path.display(), e);
                // Continue on error, leave hash as None
            }
        }
    }
    
    Ok(())
}

/// Batch hash files in parallel and update the entries
pub fn batch_hash_files(
    files: &mut Vec<FileEntry>,
    algorithm: HashAlgorithm,
) -> Result<usize, String> {
    let results = hash_files_parallel(files, algorithm, None);
    let mut success_count = 0;
    
    for (idx, result) in results {
        if let Ok(hash) = result {
            files[idx].hash = Some(hash);
            success_count += 1;
        }
    }
    
    Ok(success_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_hash_file_blake3() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Hello, World!").unwrap();
        
        let hash = hash_file_blake3(temp_file.path()).unwrap();
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64); // BLAKE3 produces 64 hex chars
    }

    #[test]
    fn test_hash_file_sha256() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Hello, World!").unwrap();
        
        let hash = hash_file_sha256(temp_file.path()).unwrap();
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64); // SHA-256 produces 64 hex chars
    }

    #[test]
    fn test_identical_content_same_hash() {
        let mut temp1 = NamedTempFile::new().unwrap();
        let mut temp2 = NamedTempFile::new().unwrap();
        
        temp1.write_all(b"Identical content").unwrap();
        temp2.write_all(b"Identical content").unwrap();
        
        let hash1 = hash_file_blake3(temp1.path()).unwrap();
        let hash2 = hash_file_blake3(temp2.path()).unwrap();
        
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_different_content_different_hash() {
        let mut temp1 = NamedTempFile::new().unwrap();
        let mut temp2 = NamedTempFile::new().unwrap();
        
        temp1.write_all(b"Content A").unwrap();
        temp2.write_all(b"Content B").unwrap();
        
        let hash1 = hash_file_blake3(temp1.path()).unwrap();
        let hash2 = hash_file_blake3(temp2.path()).unwrap();
        
        assert_ne!(hash1, hash2);
    }
}
