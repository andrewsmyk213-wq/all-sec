use tree_sitter::Node;

pub fn traverse(node: Node, depth: usize) {
    let indent = " ".repeat(depth);

    println!(
        "{}{} {:?} - {:?}",
        indent,
        node.kind(),
        node.start_position(),
        node.end_position()
    );

    let mut cursor = node.walk();

    for child in node.children(&mut cursor) {
        traverse(child, depth + 1);
    }
}
