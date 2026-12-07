# nerv-grep

Recursive byte-substring search CLI in Rust using `memmap2`.

## Usage

```fish
cargo run --release -- <pattern> <directory>
```

## Build

```fish
git clone [https://github.com/XcrusoX/nerv-grep.git](https://github.com/XcrusoX/nerv-grep.git)
cd nerv-grep
cargo build --release
```

## Behavior

- Maps files directly into memory via `memmap2` and scans lines for exact byte-slice matches (`windows(pattern.len())`).
- Recursively traverses directories while skipping hidden entries starting with `.`.
- Formats output as `path:line_number: line` using raw ANSI escape codes.
