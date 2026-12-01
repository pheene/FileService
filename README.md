# FileService

FileService is a small Rust application that periodically monitors a directory for files and executes a configured command for matching files. Scheduling is driven by cron-like patterns and regular expressions.

## Features

- Loads configuration from a JSON file
- Processes multiple jobs in parallel using threads
- Checks file names using a regex pattern
- Runs a command for each matching file
- Supports cron-like schedules
- Logs events to a rotating log file

## Requirements

- Rust / Cargo
- Python (for the example job script in the externals folder)

## Installation

1. Clone the repository
2. Build the project

```bash
git clone https://github.com/pheene/FileService
cd FileService
cargo build
```

## Configuration

The main configuration is loaded from [fileservice.cfg](fileservice.cfg). An example looks like this:

```json
{
  "threads": 2,
  "thread_delay": 60,
  "log_level": "Debug",
  "files": [
    {
      "name": "test",
      "file_name_pattern": "^test_([0-9]+).txt$",
      "cron_pattern": "0 * * * * * *",
      "command": "python3 ./externals/test.py {file}",
      "path": "./files/"
    }
  ]
}
```

### Configuration parameters

- threads: number of worker threads
- thread_delay: waiting time between runs in seconds
- log_level: logging level (for example Trace, Debug, Info, Warn, Error)
- files: list of jobs to process

Each job contains:

- name: job name
- file_name_pattern: regex for file names
- cron_pattern: schedule in cron format
- command: command to execute; {file} is replaced with the matched file path
- path: directory to search for files

## Running

```bash
cargo run
```

The program reads the configuration from [fileservice.cfg](fileservice.cfg) and starts the jobs according to the defined schedules.

## Logs

Logs are stored in the ./logs folder. The logger uses rolling log files to keep the log size under control.

## Project structure

```text
src/
  main.rs        # entry point
  config.rs      # configuration model
  job.rs         # job logic and file handling
files/           # example folder for input files
externals/       # helper or example scripts
logs/            # log files
fileservice.cfg  # configuration file
```