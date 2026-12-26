use super::language::Language;
use std::fs;
use std::path::Path;
use tree_sitter::{Parser, Tree};

pub fn parse_directory(path: &Path, lang: Language) -> Option<Tree> {
    let code = fs::read_to_string(path).ok()?;
    let mut parser = Parser::new();

    let grammar = match lang {
        Language::Rust => tree_sitter_rust::LANGUAGE,
        Language::Python => tree_sitter_python::LANGUAGE,
        Language::C => tree_sitter_c::LANGUAGE,
        Language::Cpp => tree_sitter_cpp::LANGUAGE,
        Language::JavaScript => tree_sitter_javascript::LANGUAGE,
        Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        Language::Go => tree_sitter_go::LANGUAGE,
        Language::Java => tree_sitter_java::LANGUAGE,
        Language::Unknown => return None,
    };

    parser.set_language(&grammar.into()).ok()?;
    parser.parse(&code, None)
}
