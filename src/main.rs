use memmap2::Mmap;
use std::fs::File;
use std::io::{self};
use std::path::Path;

fn search_file(path: &Path, pattern: &[u8]) -> io::Result<()> {
    let file = File::open(path)?;
    let mmap = unsafe { Mmap::map(&file)? };

    for (line_num, line) in mmap.split(|&b| b == b'\n').enumerate() {
        if line.windows(pattern.len()).any(|window| window == pattern) {
            let line_str = String::from_utf8_lossy(line);
            // Raw ANSI escape sequences: \x1b[32m (Green), \x1b[33m (Yellow), \x1b[0m (Reset)
            println!(
                "\x1b[32m{}\x1b[0m:\x1b[33m{}\x1b[0m: {}",
                path.display(),
                line_num + 1,
                line_str
            );
        }
    }
    Ok(())
}

fn visit_dirs(dir: &Path, pattern: &[u8]) -> io::Result<()> {
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.starts_with('.'))
                {
                    continue;
                }
                visit_dirs(&path, pattern)?;
            } else if path.is_file() {
                let _ = search_file(&path, pattern);
            }
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("USAGE: nerv-grep <pattern> <directory>");
        std::process::exit(1);
    }

    let pattern = args[1].as_bytes();
    let dir = Path::new(&args[2]);

    println!("\x1b[1;34mN.E.R.V. SEARCH ENGINE ACTIVE...\x1b[0m");
    if let Err(e) = visit_dirs(dir, pattern) {
        eprintln!("Error scanning directory: {}", e);
    }
}
