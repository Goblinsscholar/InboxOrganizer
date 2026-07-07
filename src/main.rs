mod config;
mod classifier;
mod utils;
mod organizer;

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use organizer::organize_directory;

fn main() {
    // Parse command line arguments
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: InboxOrganizer.exe <directory_path>");
        eprintln!();
        eprintln!("Organizes files in the specified directory into categorized subfolders.");
        eprintln!("Example: InboxOrganizer.exe \"C:\\Users\\Me\\Downloads\"");
        wait_for_enter_if_debug();
        std::process::exit(1);
    }

    let dir_path = PathBuf::from(&args[1]);

    // Check that the path exists and is a directory
    if !dir_path.exists() {
        eprintln!("Error: Path does not exist: {}", dir_path.display());
        wait_for_enter_if_debug();
        std::process::exit(1);
    }

    if !dir_path.is_dir() {
        eprintln!("Error: Path is not a directory: {}", dir_path.display());
        wait_for_enter_if_debug();
        std::process::exit(1);
    }

    // Load configuration
    // Look for config/extensions.json relative to the executable
    let config_path = if let Ok(exe_path) = env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            exe_dir.join("config").join("extensions.json")
        } else {
            PathBuf::from("config/extensions.json")
        }
    } else {
        PathBuf::from("config/extensions.json")
    };

    let config = match config::ExtensionConfig::load(&config_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Fatal error loading config: {e}");
            wait_for_enter_if_debug();
            std::process::exit(1);
        }
    };

    // Start organizing
    println!("Scanning...");
    println!();

    let result = organize_directory(&dir_path, &config, Some(&|filename, category| {
        println!("  Move:");
        println!("    {filename}");
        println!("    → {category}");
        println!();
    }));

    // Print summary
    println!("Done. {} files processed.", result.success);

    if !result.failures.is_empty() {
        eprintln!();
        eprintln!("{} file(s) failed:", result.failures.len());
        for (name, error) in &result.failures {
            eprintln!("  {name}: {error}");
        }
    }

    if result.skipped > 0 {
        println!("({} directories/symlinks skipped)", result.skipped);
    }

    wait_for_enter_if_debug();

    if result.failures.is_empty() {
        std::process::exit(0);
    } else {
        std::process::exit(1);
    }
}

/// Wait for user to press Enter in debug mode; do nothing in release mode.
fn wait_for_enter_if_debug() {
    if cfg!(debug_assertions) {
        print!("\nPress Enter to exit...");
        let _ = io::stdout().flush();
        let mut _input = String::new();
        let _ = io::stdin().read_line(&mut _input);
    }
}
