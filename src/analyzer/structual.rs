use tree_sitter::Node;

// extract function name from a syntax tree node
pub fn analyze_structure(node: Node, source: &str) -> Option<String> {
    let name = node.child_by_field_name("name")?;
    let text = name.utf8_text(source.as_bytes()).ok()?;

    Some(text.to_owned())
}

// extract function parameters from a syntax tree node
pub fn analyze_parameters(node: Node, source: &str) -> Vec<String> {
    let mut result = Vec::new();

    let Some(parameters) = node.child_by_field_name("parameters") else {
        return result;
    };

    let mut cursor = parameters.walk();

    for parameter in parameters.named_children(&mut cursor) {
        if let Ok(text) = parameter.utf8_text(source.as_bytes()) {
            result.push(text.to_owned());
        }
    }

    result
}

pub fn analyze_call(node: Node, source: &str) -> Option<String> {
    if node.kind() != "call_expression" {
        return None;
    }

    let function = node.child_by_field_name("function")?;
    let text = function.utf8_text(source.as_bytes()).ok()?;

    Some(text.to_owned())
}
