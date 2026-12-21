use vexr_view::Node;

pub fn render_html(node: &Node) -> String {
    match node {
        Node::Text(value) => value.clone(),
        Node::Element(element) => {
            let attributes = element
                .attributes
                .iter()
                .map(|attribute| format!(" {}=\"{}\"", attribute.name, attribute.value))
                .collect::<String>();
            let children = element.children.iter().map(render_html).collect::<String>();

            format!("<{tag}{attributes}>{children}</{tag}>", tag = element.tag)
        }
        Node::Fragment(children) => children.iter().map(render_html).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vexr_view::{Attribute, Element};

    #[test]
    fn renders_nested_html() {
        let node = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![Attribute {
                name: "class".to_owned(),
                value: "card".to_owned(),
            }],
            children: vec![Node::text("hello")],
        });

        assert_eq!(render_html(&node), "<div class=\"card\">hello</div>");
    }
}
