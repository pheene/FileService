mod config;
mod job;

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use std::{thread, thread::JoinHandle};

use log::LevelFilter;
use log4rs::append::rolling_file::RollingFileAppender;
use log4rs::append::rolling_file::policy::compound::CompoundPolicy;
use log4rs::append::rolling_file::policy::compound::roll::fixed_window::FixedWindowRoller;
use log4rs::append::rolling_file::policy::compound::trigger::size::SizeTrigger;
use log4rs::config::{Appender, Config, Root};
use log4rs::encode::pattern::PatternEncoder;
use signal_hook::consts::signal::{SIGINT, SIGTERM};
use signal_hook::flag as signal_flag;

use config::FileServiceConfig;
use job::Job;

fn init_logging(log_level: LevelFilter) -> Result<(), String> {
    if let Err(e) = fs::create_dir_all("logs") {
        return Err(format!("Failed to create logs directory: {}", e));
    }

    let pattern: &str = "{d(%Y-%m-%d %H:%M:%S)} [{l}]: {m}\n";
    let encoder: PatternEncoder = PatternEncoder::new(pattern);

    let roller: FixedWindowRoller =
        match FixedWindowRoller::builder().build("logs/fileservice.{}.log", 10) {
            Ok(r) => r,
            Err(e) => return Err(format!("Failed to create logging roller: {}", e)),
        };

    let trigger: SizeTrigger = SizeTrigger::new(10 * 1024 * 1024);

    let policy: CompoundPolicy = CompoundPolicy::new(Box::new(trigger), Box::new(roller));

    let appender: RollingFileAppender = match RollingFileAppender::builder()
        .encoder(Box::new(encoder))
        .build("logs/fileservice.log", Box::new(policy))
    {
        Ok(a) => a,
        Err(e) => return Err(format!("Failed to create logging appender: {}", e)),
    };

    let config: Config = match Config::builder()
        .appender(Appender::builder().build("file", Box::new(appender)))
        .build(Root::builder().appender("file").build(log_level))
    {
        Ok(c) => c,
        Err(e) => return Err(format!("Failed to build logging config: {}", e)),
    };

    if let Err(e) = log4rs::init_config(config) {
        return Err(format!("Failed to initialize logging: {}", e));
    }

    Ok(())
}

fn main() {
    let file_service_config: FileServiceConfig =
        match FileServiceConfig::load_from_file("./fileservice.cfg") {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to load file service configuration: {}", e);
                return;
            }
        };

    if let Err(e) = init_logging(file_service_config.log_level()) {
        eprintln!("Logging initialization failed: {}", e);
        return;
    }

    log::info!("FileService started.");

    let jobs: Vec<Job> = match Job::init_jobs_list(file_service_config.files()) {
        Ok(v) => v,
        Err(e) => {
            log::error!("Failed to initialize jobs: {}.", e);
            return;
        }
    };
    log::debug!("{} job(s) initialized.", jobs.len());

    let threads: u8 = file_service_config.threads();
    let jobs: Arc<Mutex<Vec<Job>>> = Arc::new(Mutex::new(jobs));
    let mut handles: Vec<JoinHandle<()>> = Vec::with_capacity(threads as usize);
    let terminate = Arc::new(AtomicBool::new(false));

    if let Err(e) = signal_flag::register(SIGINT, Arc::clone(&terminate)) {
        log::error!("Failed to register SIGINT handler: {}", e);
        return;
    }
    if let Err(e) = signal_flag::register(SIGTERM, Arc::clone(&terminate)) {
        log::error!("Failed to register SIGTERM handler: {}", e);
        return;
    }

    for _ in 0..file_service_config.threads() {
        let thread_delay: u64 = file_service_config.thread_delay();
        let jobs_clone: Arc<Mutex<Vec<Job>>> = Arc::clone(&jobs);
        let terminate_clone = Arc::clone(&terminate);
        let handle: JoinHandle<()> = thread::spawn(move || {
            loop {
                if terminate_clone.load(Ordering::Relaxed) {
                    break;
                }

                let mut job: Job;
                {
                    let mut jobs_guard: MutexGuard<'_, Vec<Job>> = match jobs_clone.lock() {
                        Ok(v) => v,
                        Err(e) => {
                            log::error!("Failed to acquire job lock: {}", e);
                            continue;
                        }
                    };

                    let position: usize = match jobs_guard.iter().position(|j| j.is_due()) {
                        Some(p) => p,
                        None => continue,
                    };

                    job = jobs_guard.remove(position);
                }
                job.execute();

                job = match job.next_job() {
                    Ok(j) => j,
                    Err(e) => {
                        log::error!("Failed to create next job: {}", e);
                        continue;
                    }
                };
                {
                    let mut jobs_guard: MutexGuard<'_, Vec<Job>> = match jobs_clone.lock() {
                        Ok(v) => v,
                        Err(e) => {
                            log::error!("Failed to acquire job lock: {}", e);
                            continue;
                        }
                    };
                    jobs_guard.push(job);
                }

                thread::sleep(std::time::Duration::from_secs(thread_delay));
            }
        });
        handles.push(handle);
    }

    while !terminate.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_secs(1));
    }
    log::debug!("Signal received, shutting down");

    for handle in handles {
        if let Err(e) = handle.join() {
            log::error!("Failed to join thread: {:?}", e);
        }
    }
}
