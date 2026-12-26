pub mod language;
pub mod source;
pub mod syntax;
pub mod traversal;

use std::path::Path;

use language::Language;

pub fn parse_and_print(file: &Path, lang: Language) {
    let tree = syntax::parse_directory(file, lang);

    match tree {
        Some(tree) => {
            traversal::traverse(tree.root_node(), 0);
        }
        None => {
            println!("Could not parse: {}", file.display());
        }
    }
}
