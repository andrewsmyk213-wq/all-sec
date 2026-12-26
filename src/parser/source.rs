use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// gets a directory path
pub fn explore_files() -> Vec<PathBuf> {
    print!("Enter your file or project path: ");
    io::stdout().flush().unwrap(); // to let text appear before the input

    //read diresctory path from stdin
    let mut project_directory = String::new();
    io::stdin()
        .read_line(&mut project_directory)
        .expect("Could not read a line");

    let project_directory = project_directory.trim();
    println!("Working with the project: {}", project_directory);

    let mut files = Vec::new();

    collect_files(Path::new(project_directory), &mut files).expect("Could not collect files");

    files
}

pub fn collect_files(path: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    if path.is_file() {
        files.push(path.to_path_buf());
    } else if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;

            if entry.file_type()?.is_symlink() {
                continue;
            }

            collect_files(&entry.path(), files)?;
        }
    }

    Ok(())
}
