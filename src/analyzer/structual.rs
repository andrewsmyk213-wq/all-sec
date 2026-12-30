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

// extract the calle from a function call node
pub fn analyze_call(node: Node, source: &str) -> Option<String> {
    if node.kind() != "call_expression" {
        return None;
    }

    let function = node.child_by_field_name("function")?;
    let text = function.utf8_text(source.as_bytes()).ok()?;

    Some(text.to_owned())
}

// extract arguments from a function call
pub fn analyze_arguments(node: Node, source: &str) -> Vec<String> {
    let mut result = Vec::new();

    let Some(arguments) = node.child_by_field_name("arguments") else {
        return result;
    };

    let mut cursor = arguments.walk();

    for argument in arguments.named_children(&mut cursor) {
        if let Ok(text) = argument.utf8_text(source.as_bytes()) {
            result.push(text.to_owned());
        }
    }

    result
}

// extract a variable binding and initial value
pub fn analyze_variable(node: Node, source: &str) -> Option<(String, String)> {
    if node.kind() != "let_declaration" {
        return None;
    }

    let pattern = node.child_by_field_name("pattern")?;
    let value = node.child_by_field_name("value")?;

    let name = pattern.utf8_text(source.as_bytes()).ok()?;
    let expression = value.utf8_text(source.as_bytes()).ok()?;

    Some((name.to_owned(), expression.to_owned()))
}

// extract the condition from an if expression
pub fn analyze_condition(node: Node, source: &str) -> Option<String> {
    if node.kind() != "if_expresion" {
        return None;
    }

    let condition = node.child_by_field_name("condition")?;
    let text = condition.utf8_text(source.as_bytes()).ok()?;

    Some(text.to_owned())
}
