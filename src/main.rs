mod parser;

fn main() {
    let files = parser::source::explore_files();

    for file in files {
        let lang = parser::language::identify_language(&file);
        println!("{}: {:?}", file.display(), lang);
        parser::parse_and_print(&file, lang);
    }
}
