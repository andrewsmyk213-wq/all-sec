use std::fs;
use std::io::{self, Write};
use std::path::Path;

pub fn explore_files() {
    println!("Enter your project directory: ");
    io::stdout().flush().unwrap(); // to let text appear before the input

    let mut project_directory = String::new();
    io::stdin()
        .read_line(&mut project_directory)
        .expect("Could not read a line");

    let project_directory = project_directory.trim();
    println!("Working with the project: {}", project_directory);

    let directory_path = Path::new(project_directory);
    let read_directory = fs::read_dir(directory_path).expect("Could not open directory");

    for read_files in read_directory {
        let read_files = read_files.expect("Could not read files");

        let path = read_files.path();
        println!("{}", path.display());
    }
}
