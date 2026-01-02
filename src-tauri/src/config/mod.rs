//! Configuration module - settings and extension lists

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::fs;

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Filter mode: "known" or "all"
    pub filter_mode: String,
    
    /// Hash algorithm: "blake3" or "sha256"
    pub hash_algorithm: String,
    
    /// Maximum concurrent hash operations
    pub max_hash_threads: usize,
    
    /// Standard photo extensions
    pub photo_extensions: HashSet<String>,
    
    /// RAW photo extensions
    pub raw_photo_extensions: HashSet<String>,
    
    /// Video extensions
    pub video_extensions: HashSet<String>,
    
    /// Document extensions
    pub document_extensions: HashSet<String>,
    
    /// Code and config extensions
    pub code_extensions: HashSet<String>,
    
    /// All known extensions combined (for Mode A filtering)
    #[serde(skip)]
    pub known_extensions: HashSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        let photo_extensions: HashSet<String> = [
            "jpg", "jpeg", "png", "heic", "tif", "tiff", "webp", "bmp",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        
        let raw_photo_extensions: HashSet<String> = [
            "cr2", "cr3", "nef", "arw", "orf", "rw2", "dng", "pef", "srw", "raf",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        
        let video_extensions: HashSet<String> = [
            "mp4", "mov", "avi", "mkv", "mts", "m2ts", "wmv",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        
        let document_extensions: HashSet<String> = [
            "txt", "md", "rtf", "pdf",
            "doc", "docx", "dot", "dotx",
            "xls", "xlsx",
            "ppt", "pptx",
            "csv",
            "odt", "ods", "odp",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        
        let code_extensions: HashSet<String> = [
            "py", "js", "ts", "java", "c", "cpp", "h", "cs", "go", "rs",
            "html", "css", "json", "xml", "yaml", "yml", "sql",
            "sh", "ps1", "ini", "cfg", "toml",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        
        let mut known_extensions = HashSet::new();
        known_extensions.extend(photo_extensions.clone());
        known_extensions.extend(raw_photo_extensions.clone());
        known_extensions.extend(video_extensions.clone());
        known_extensions.extend(document_extensions.clone());
        known_extensions.extend(code_extensions.clone());
        
        Self {
            filter_mode: "known".to_string(),
            hash_algorithm: "blake3".to_string(),
            max_hash_threads: num_cpus::get().min(8),
            photo_extensions,
            raw_photo_extensions,
            video_extensions,
            document_extensions,
            code_extensions,
            known_extensions,
        }
    }
}

impl Settings {
    /// Rebuild the combined known_extensions set
    pub fn rebuild_known_extensions(&mut self) {
        self.known_extensions.clear();
        self.known_extensions.extend(self.photo_extensions.clone());
        self.known_extensions.extend(self.raw_photo_extensions.clone());
        self.known_extensions.extend(self.video_extensions.clone());
        self.known_extensions.extend(self.document_extensions.clone());
        self.known_extensions.extend(self.code_extensions.clone());
    }
    
    /// Load settings from config file
    pub fn load() -> Self {
        let config_path = Self::config_path();
        
        if config_path.exists() {
            if let Ok(content) = fs::read_to_string(&config_path) {
                if let Ok(mut settings) = toml::from_str::<Settings>(&content) {
                    settings.rebuild_known_extensions();
                    return settings;
                }
            }
        }
        
        let default = Self::default();
        default.save().ok(); // Create default config file
        default
    }
    
    /// Save settings to config file
    pub fn save(&self) -> Result<(), String> {
        let config_path = Self::config_path();
        
        // Ensure directory exists
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {}", e))?;
        }
        
        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;
        
        fs::write(&config_path, content)
            .map_err(|e| format!("Failed to write config file: {}", e))?;
        
        Ok(())
    }
    
    /// Get the config file path
    fn config_path() -> PathBuf {
        let mut path = dirs_next::config_dir()
            .unwrap_or_else(|| PathBuf::from("."));
        path.push("FileDjinn");
        path.push("settings.toml");
        path
    }
}

/// Serializable settings for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsDto {
    pub filter_mode: String,
    pub hash_algorithm: String,
    pub max_hash_threads: usize,
    pub photo_extensions: Vec<String>,
    pub raw_photo_extensions: Vec<String>,
    pub video_extensions: Vec<String>,
    pub document_extensions: Vec<String>,
    pub code_extensions: Vec<String>,
}

impl From<&Settings> for SettingsDto {
    fn from(s: &Settings) -> Self {
        Self {
            filter_mode: s.filter_mode.clone(),
            hash_algorithm: s.hash_algorithm.clone(),
            max_hash_threads: s.max_hash_threads,
            photo_extensions: s.photo_extensions.iter().cloned().collect(),
            raw_photo_extensions: s.raw_photo_extensions.iter().cloned().collect(),
            video_extensions: s.video_extensions.iter().cloned().collect(),
            document_extensions: s.document_extensions.iter().cloned().collect(),
            code_extensions: s.code_extensions.iter().cloned().collect(),
        }
    }
}

impl From<SettingsDto> for Settings {
    fn from(dto: SettingsDto) -> Self {
        let mut settings = Self {
            filter_mode: dto.filter_mode,
            hash_algorithm: dto.hash_algorithm,
            max_hash_threads: dto.max_hash_threads,
            photo_extensions: dto.photo_extensions.into_iter().collect(),
            raw_photo_extensions: dto.raw_photo_extensions.into_iter().collect(),
            video_extensions: dto.video_extensions.into_iter().collect(),
            document_extensions: dto.document_extensions.into_iter().collect(),
            code_extensions: dto.code_extensions.into_iter().collect(),
            known_extensions: HashSet::new(),
        };
        settings.rebuild_known_extensions();
        settings
    }
}
