use std::fs;

use log::LevelFilter;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileServiceConfig {
    threads: u8,
    thread_delay: u64,
    log_level: String,
    files: Vec<FileConfig>,
}

impl FileServiceConfig {
    pub fn new(threads: u8, thread_delay: u64, log_level: String, files: Vec<FileConfig>) -> Self {
        Self {
            threads,
            thread_delay,
            log_level,
            files,
        }
    }

    pub fn threads(&self) -> u8 {
        if self.threads == 0 {
            return 1;
        }
        self.threads
    }

    pub fn thread_delay(&self) -> u64 {
        if self.thread_delay == 0 {
            return 60;
        }
        self.thread_delay
    }

    pub fn log_level(&self) -> LevelFilter {
        match self.log_level.to_lowercase().as_str() {
            "trace" => LevelFilter::Trace,
            "debug" => LevelFilter::Debug,
            "info" => LevelFilter::Info,
            "warn" => LevelFilter::Warn,
            "error" => LevelFilter::Error,
            _ => LevelFilter::Error,
        }
    }

    pub fn files(&self) -> &Vec<FileConfig> {
        &self.files
    }

    pub fn load_from_file(file_path: &str) -> Result<Self, String> {
        let json_content: String = match fs::read_to_string(file_path) {
            Ok(content) => content,
            Err(e) => return Err(format!("Failed to read configuration file: {}", e)),
        };
        let config: Self = match serde_json::from_str(&json_content) {
            Ok(c) => c,
            Err(e) => return Err(format!("Failed to parse configuration file: {}", e)),
        };
        Ok(config)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileConfig {
    name: String,
    file_name_pattern: String,
    cron_pattern: String,
    command: String,
    path: String,
}

impl FileConfig {
    pub fn new(
        name: String,
        file_name_pattern: String,
        cron_pattern: String,
        command: String,
        path: String,
    ) -> Self {
        Self {
            name,
            file_name_pattern,
            cron_pattern,
            command,
            path,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn file_name_pattern(&self) -> &str {
        &self.file_name_pattern
    }

    pub fn cron_pattern(&self) -> &str {
        &self.cron_pattern
    }

    pub fn command(&self) -> &str {
        &self.command
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}
