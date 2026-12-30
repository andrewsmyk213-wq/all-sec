pub mod structual;

use std::io::Cursor;

use tree_sitter::Node;

pub fn analyze(node: Node, source: &str) {
    match node.kind() {
        "function_item" => {
            let _name = structual::analyze_structure(node, source);
            let _parameters = structual::analyze_parameters(node, source);
        }

        "call_expression" => {
            let _call = structual::analyze_call(node, source);
            let _arguments = structual::analyze_arguments(node, source);
        }

        "let_declaration" => {
            let _variable = structual::analyze_variable(node, source);
        }

        "if_expression" => {
            let _condition = structual::analyze_condition(node, source);
        }

        _ => {}
    }

    let mut cursor = node.walk();

    for child in node.named_children(&mut cursor) {
        analyze(child, source);
    }
}
