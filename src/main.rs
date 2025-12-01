use allure_result_parser::process_json_file;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!(
            "Usage: {} <absolute_directory_path> <output_file_path>",
            args[0]
        );
        std::process::exit(1);
    }
    let dir_path = &args[1];
    let output_file_path = &args[2];
    let path = Path::new(dir_path);
    if !path.is_dir() {
        eprintln!("Provided path is not a directory: {}", dir_path);
        std::process::exit(1);
    }

    let mut json_count = 0;
    let mut unique_names = HashSet::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_path = entry.path();
        if file_path.extension().is_some_and(|ext| ext == "json") {
            json_count += 1;
            if let Ok(Some(name)) = process_json_file(&file_path) {
                unique_names.insert(name);
            }
        }
    }
    println!("JSON files found: {}", json_count);
    for name in &unique_names {
        println!("{}", name);
    }

    let mut file = fs::File::create(output_file_path)?;
    for name in &unique_names {
        writeln!(file, "{}", name)?;
    }

    Ok(())
}
