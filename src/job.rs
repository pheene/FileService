use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::str::FromStr;

use chrono::{DateTime, Utc};
use cron::Schedule;
use regex::Regex;

use crate::config::FileConfig;

pub struct Job {
    file_config: FileConfig,
    run_at: DateTime<Utc>,
}

impl Job {
    pub fn new(file_config: FileConfig) -> Result<Self, String> {
        let schedule: Schedule = match Schedule::from_str(file_config.cron_pattern()) {
            Ok(s) => s,
            Err(e) => {
                return Err(format!(
                    "Failed to parse cron pattern '{}': {}",
                    file_config.cron_pattern(),
                    e
                ));
            }
        };
        let run_at: DateTime<Utc> = match schedule.upcoming(Utc).next() {
            Some(dt) => dt,
            None => {
                return Err(format!(
                    "Failed to calculate next run time for cron pattern '{}'",
                    file_config.cron_pattern()
                ));
            }
        };

        Ok(Self {
            file_config,
            run_at,
        })
    }

    pub fn file_config(&self) -> &FileConfig {
        &self.file_config
    }

    pub fn run_at(&self) -> DateTime<Utc> {
        self.run_at
    }

    pub fn is_due(&self) -> bool {
        Utc::now() >= self.run_at
    }

    pub fn execute(&self) {
        log::info!("Running job '{}'", self.file_config.name());

        let files: Vec<String> =
            match self.list_relevant_files(self.file_config.file_name_pattern()) {
                Ok(f) => f,
                Err(e) => {
                    log::error!(
                        "Failed to list files for job '{}': {}",
                        self.file_config.name(),
                        e
                    );
                    return;
                }
            };
        log::debug!(
            "Found {} file(s) for job '{}'",
            files.len(),
            self.file_config.name()
        );

        for file in files {
            log::debug!(
                "Processing file '{}' for job '{}'",
                &file,
                self.file_config.name()
            );

            let command: String = self.file_config.command().replace("{file}", &file);

            let mut cmd: Option<&str> = None;
            let mut args: Option<Vec<&str>> = None;
            for (i, part) in command.split_whitespace().enumerate() {
                if i == 0 {
                    cmd = Some(part);
                } else {
                    match args {
                        Some(ref mut a) => a.push(part),
                        None => args = Some(vec![part]),
                    };
                }
            }

            let cmd: &str = match cmd {
                Some(c) => c,
                None => {
                    log::error!("No command specified for job '{}'", self.file_config.name());
                    return;
                }
            };
            let args: Vec<&str> = match args {
                Some(a) => a,
                None => Vec::new(),
            };

            let output: Output = match Command::new(cmd).args(&args).output() {
                Ok(o) => o,
                Err(e) => {
                    log::error!("Failed to execute job '{}': {}", self.file_config.name(), e);
                    return;
                }
            };

            if output.status.success() {
                log::info!(
                    "Job '{}' completed successfully with output: {}",
                    self.file_config.name(),
                    String::from_utf8_lossy(&output.stdout)
                        .to_owned()
                        .replace("\n", "")
                );
            } else {
                log::error!(
                    "Job '{}' failed with output: {}",
                    self.file_config.name(),
                    String::from_utf8_lossy(&output.stderr)
                        .to_owned()
                        .replace("\n", "")
                );
            }
        }
    }

    pub fn next_job(self) -> Result<Self, String> {
        Ok(Job::new(self.file_config)?)
    }

    fn list_relevant_files(&self, file_name_pattern: &str) -> Result<Vec<String>, String> {
        let mut files: Vec<String> = Vec::new();

        let file_name_pattern: Regex = match Regex::new(file_name_pattern) {
            Ok(r) => r,
            Err(e) => {
                return Err(format!(
                    "Failed to compile file name pattern '{}': {}",
                    file_name_pattern, e
                ));
            }
        };

        let entries = match fs::read_dir(self.file_config.path()) {
            Ok(e) => e,
            Err(e) => {
                return Err(format!(
                    "Failed to read search path '{}': {}",
                    self.file_config.path(),
                    e
                ));
            }
        };

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    log::error!("Failed to read directory entry: {}", e);
                    continue;
                }
            };
            let file_name = match entry.file_name().into_string() {
                Ok(n) => n,
                Err(_) => {
                    log::error!("Failed to convert file name to string");
                    continue;
                }
            };

            if file_name_pattern.is_match(&file_name) {
                let path: PathBuf = entry.path();
                files.push(path.to_string_lossy().to_string());
            }
        }

        Ok(files)
    }

    pub fn init_jobs_list(file_configs: &Vec<FileConfig>) -> Result<Vec<Self>, String> {
        let mut jobs = Vec::new();
        for file_config in file_configs {
            jobs.push(Self::new(file_config.clone())?);
        }

        Ok(jobs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_job_creation_with_valid_cron() {
        let file_config = FileConfig::new(
            "test_job".to_string(),
            "/path/to/file".to_string(),
            "0 0 * * * * *".to_string(),
            "test command".to_string(),
            "/path/to/search".to_string(),
        );

        let result = Job::new(file_config);
        assert!(
            result.is_ok(),
            "Job creation should succeed with valid cron pattern"
        );
    }

    #[test]
    fn test_job_creation_with_invalid_cron() {
        let file_config = FileConfig::new(
            "test_job".to_string(),
            "/path/to/file".to_string(),
            "invalid cron pattern".to_string(),
            "test command".to_string(),
            "/path/to/search".to_string(),
        );

        let result = Job::new(file_config);
        assert!(
            result.is_err(),
            "Job creation should fail with invalid cron pattern"
        );
    }

    #[test]
    fn test_next_job() {
        let file_config = FileConfig::new(
            "test_job".to_string(),
            "/path/to/file".to_string(),
            "0 0 * * * * *".to_string(),
            "test command".to_string(),
            "/path/to/search".to_string(),
        );

        let job = Job::new(file_config).expect("Should create job successfully");
        let next_job = job.next_job();
        assert_eq!(next_job.is_ok(), true);
        let next_job: Job = next_job.unwrap();

        assert_eq!(next_job.file_config().name(), "test_job");
    }

    #[test]
    fn test_regex_pattern() {
        let pattern = Regex::new("^test_[0-9]+.txt$").unwrap();

        assert_eq!(pattern.is_match("test_1.txt"), true);
        assert_eq!(pattern.is_match("test_1.txta"), false);
        assert_eq!(pattern.is_match("atest_1.txt"), false);
    }
}
