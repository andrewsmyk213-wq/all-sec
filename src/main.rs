mod language;
mod source;

fn main() {
    let files = source::explore_files();

    for file in files {
        let lang = language::identify_language(&file);
        println!("{}: {:?}", file.display(), lang);
    }
}
