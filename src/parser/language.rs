use std::path::Path;

#[derive(Debug)]
pub enum Language {
    Rust,
    Python,
    C,
    Cpp,
    JavaScript,
    TypeScript,
    Go,
    Java,
    Unknown,
}

// identify programming language
pub fn identify_language(path: &Path) -> Language {
    let extension = path.extension().and_then(|ext| ext.to_str());

    match extension {
        Some("rs") => Language::Rust,
        Some("py") => Language::Python,
        Some("c") => Language::C,
        Some("cpp" | "cc" | "cxx") => Language::Cpp,
        Some("js") => Language::JavaScript,
        Some("ts") => Language::TypeScript,
        Some("go") => Language::Go,
        Some("java") => Language::Java,
        _ => Language::Unknown,
    }
}
