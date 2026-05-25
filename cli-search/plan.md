# rGrep: High-Performance CLI Search

## Overview
A lightning-fast, command-line file search utility inspired by `grep`. It recursively scans directories for a specific regex pattern and prints the file path, line number, and matched text. It leverages Rust's fearless concurrency to scan hundreds of files simultaneously.

## Learning Objectives
* **Data Parallelism:** Using the `rayon` crate to convert sequential file-reading iterators into parallel processing streams.
* **Advanced Error Handling:** Utilizing custom `Result` types and the `?` operator to gracefully handle permission denied errors or unreadable binary files without crashing.
* **Lifetime Management:** Passing string slices (`&str`) from the read buffer directly to the output formatter to avoid unnecessary memory allocations, requiring explicit lifetime annotations.

## Architecture
1. **CLI Parsing:** Parses the search pattern and target directory from standard input arguments.
2. **Directory Traversal:** Recursively walks the target directory to build a list of file paths.
3. **Parallel Processing:** Hands the list of paths to Rayon's parallel iterator. Each thread opens a file, reads it line-by-line, and executes the Regex match.
4. **Thread-Safe Output:** Coordinates standard output so that lines from different threads do not interleave on the terminal screen.

## Getting Started
### Prerequisites
* Rust and Cargo installed.
* `rayon` and `regex` crates added to dependencies.

### Running the Project
1. Build the binary: `cargo build --release`
2. Run a search: `./target/release/rgrep "search_term" ./target_directory`