use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub fn explore_files() -> Vec<PathBuf> {
    print!("Enter your project directory: ");
    io::stdout().flush().unwrap(); // to let text appear before the input

    //read diresctory path from stdin
    let mut project_directory = String::new();
    io::stdin()
        .read_line(&mut project_directory)
        .expect("Could not read a line");

    let project_directory = project_directory.trim();
    println!("Working with the project: {}", project_directory);

    // open target directory and read it
    let directory_path = Path::new(project_directory);
    let read_directory = fs::read_dir(directory_path).expect("Could not open directory");

    // iterate through directory and return their path
    let mut files = Vec::new();
    for read_files in read_directory {
        let read_files = read_files.expect("Could not read files");
        let path = read_files.path();

        if path.is_file() {
            files.push(path);
        }
    }

    return files;
}
