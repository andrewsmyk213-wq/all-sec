use super::language::Language;
use std::fs;
use std::path::Path;
use tree_sitter::{Parser, Tree};

pub fn parse_directory(path: &Path, lang: Language) -> Option<Tree> {
    let code = fs::read_to_string(path).ok()?;
    let mut parser = Parser::new();

    match lang {
        Language::Rust => {
            parser
                .set_language(&tree_sitter_rust::LANGUAGE.into())
                .ok()?;
        }
        _ => return None,
    }

    parser.parse(&code, None)
}
