use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rayon::prelude::*;
use regex::Regex;
use walkdir::WalkDir;

type SearchResult<'a> = Result<(), SearchError<'a>>;

#[derive(Debug)]
enum SearchError<'a> {
    Io(io::Error, &'a Path),
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <pattern> <directory>", args[0]);
        std::process::exit(1);
    }

    let pattern = &args[1];
    let root = Path::new(&args[2]);

    if !root.exists() {
        eprintln!("Error: path does not exist: {}", root.display());
        std::process::exit(1);
    }

    let re = match Regex::new(pattern) {
        Ok(re) => re,
        Err(err) => {
            eprintln!("Error: invalid regex pattern: {err}");
            std::process::exit(1);
        }
    };

    let files = collect_files(root);
    if files.is_empty() {
        eprintln!("No files found under {}", root.display());
        std::process::exit(0);
    }

    let stdout_lock = Mutex::new(());

    files.par_iter().for_each(|path| {
        if let Err(SearchError::Io(err, path)) = search_file(path, &re, &stdout_lock) {
            if err.kind() != io::ErrorKind::PermissionDenied {
                eprintln!("Warning: could not read {}: {err}", path.display());
            }
        }
    });
}

fn collect_files(root: &Path) -> Vec<PathBuf> {
    WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect()
}

fn search_file<'a>(
    path: &'a Path,
    re: &Regex,
    stdout_lock: &Mutex<()>,
) -> SearchResult<'a> {
    let file = File::open(path).map_err(|e| SearchError::Io(e, path))?;
    let reader = BufReader::new(file);

    for (line_num, line_result) in reader.lines().enumerate() {
        let line = match line_result {
            Ok(line) => line,
            Err(err) if err.kind() == io::ErrorKind::InvalidData => continue,
            Err(err) => return Err(SearchError::Io(err, path)),
        };

        if re.is_match(line.as_str()) {
            let _guard = stdout_lock.lock().expect("stdout lock poisoned");
            println!("{}:{}:{}", path.display(), line_num + 1, line);
        }
    }

    Ok(())
}
