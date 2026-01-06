# MiniGrep (Rust)

A high-performance, command-line search tool built in Rust. Designed with a focus on **memory efficiency** and **zero-allocation** principles.

## Why this exists?
Most tutorials implement Grep by reading the entire file into memory. This version uses **buffered reading** and **iterators** to process files of any size (even GBs) with constant memory usage ($O(1)$ space).

## 🛠 Features
- **Zero-Allocation Argument Parsing:** Uses `env::args` iterator directly instead of collecting into Vectors.
- **Memory Efficient:** Uses `std::io::BufReader` for line-by-line processing.
- **Case Sensitivity Control:** Toggles via the `IGNORE_CASE` environment variable.
- **Line Numbering:** Outputs precise location of matches.

## Quick Start
```bash
# Standard Search
cargo run -- "search_query" filename.txt

# Case Insensitive Search
$env:IGNORE_CASE="1"; cargo run -- "rust" filename.txt
