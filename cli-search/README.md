# rGrep — CLI Search

High-performance recursive file search using regex, parallelized with Rayon.

## Prerequisites

- **Rust** (rustc + cargo) — see [RUST_INSTALL.md](../RUST_INSTALL.md) for Windows, Linux, and macOS setup

## Build

```bash
cd cli-search
cargo build --release
```

The binary is at `target/release/rgrep`.

## Run

```bash
# Search for a literal or regex pattern under a directory
./target/release/rgrep "search_term" ./target_directory

# Example: find lines containing "fn main" in this project
./target/release/rgrep "fn main" .

# Regex example: lines starting with "use"
./target/release/rgrep "^use " src/
```

### Development (debug build)

```bash
cargo run -- "pattern" .
```

## Behavior

- Recursively walks the target directory (files only, no symlink following).
- Matches each line against the given regex pattern.
- Prints `path:line_number:line` for each match.
- Skips unreadable files and non-UTF-8 lines without crashing.
- Uses parallel file processing; stdout is locked so output lines do not interleave.

## Project layout

| Path | Purpose |
|------|---------|
| `src/main.rs` | CLI parsing, walk, parallel search, output |
| `Cargo.toml` | `rayon`, `regex`, `walkdir` dependencies |

See [plan.md](./plan.md) for architecture and learning objectives.
