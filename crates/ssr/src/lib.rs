use vexr_view::Node;

const VOID_ELEMENTS: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

pub fn render_html(node: &Node) -> String {
    match node {
        Node::Text(value) => escape_html(value),
        Node::Element(element) => {
            let attributes = element
                .attributes
                .iter()
                .map(|attribute| {
                    format!(" {}=\"{}\"", attribute.name, escape_html(&attribute.value))
                })
                .collect::<String>();

            if VOID_ELEMENTS.contains(&element.tag.as_str()) {
                return format!("<{}{}>", element.tag, attributes);
            }

            let children = element.children.iter().map(render_html).collect::<String>();

            format!("<{tag}{attributes}>{children}</{tag}>", tag = element.tag)
        }
        Node::Fragment(children) => children.iter().map(render_html).collect(),
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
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

    #[test]
    fn escapes_text_and_attribute_values() {
        let node = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![Attribute {
                name: "title".to_owned(),
                value: "\" onmouseover=\"alert(1)".to_owned(),
            }],
            children: vec![Node::text("<b>danger</b>")],
        });

        assert_eq!(
            render_html(&node),
            "<div title=\"&quot; onmouseover=&quot;alert(1)\">&lt;b&gt;danger&lt;/b&gt;</div>"
        );
    }

    #[test]
    fn omits_void_element_end_tags() {
        let node = Node::element("br");

        assert_eq!(render_html(&node), "<br>");
    }
}
