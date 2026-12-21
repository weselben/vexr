use vexr_view::Node;

const VOID_ELEMENTS: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const RAW_TEXT_ELEMENTS: [&str; 2] = ["script", "style"];

pub fn render_html(node: &Node) -> String {
    match node {
        Node::Text(value) => escape_html(value),
        Node::Element(element) => render_element(element),
        Node::Fragment(children) => children.iter().map(render_html).collect(),
    }
}

fn render_element(element: &vexr_view::Element) -> String {
    let tag = &element.tag;
    let attributes = element
        .attributes
        .iter()
        .map(|attribute| format!(" {}=\"{}\"", attribute.name, escape_html(&attribute.value)))
        .collect::<String>();

    if is_void_element(tag) {
        return format!("<{tag}{attributes}>");
    }

    let children = if is_raw_text_element(tag) {
        element
            .children
            .iter()
            .map(render_raw_child)
            .collect::<String>()
    } else {
        element.children.iter().map(render_html).collect()
    };

    format!("<{tag}{attributes}>{children}</{tag}>")
}

fn is_void_element(tag: &str) -> bool {
    VOID_ELEMENTS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn is_raw_text_element(tag: &str) -> bool {
    RAW_TEXT_ELEMENTS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn render_raw_child(node: &Node) -> String {
    match node {
        Node::Text(value) => escape_raw_text(value),
        other => escape_raw_text(&render_html(other)),
    }
}

fn escape_raw_text(value: &str) -> String {
    value.replace("</", "<\\/")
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

    fn element(tag: &str, children: Vec<Node>) -> Node {
        Node::Element(Element {
            tag: tag.to_owned(),
            attributes: Vec::new(),
            children,
        })
    }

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

    #[test]
    fn matches_void_elements_case_insensitively() {
        let node = Node::element("BR");

        assert_eq!(render_html(&node), "<BR>");
    }

    #[test]
    fn preserves_script_text_semantics() {
        let node = element("script", vec![Node::text("const x = \"ready\";")]);

        assert_eq!(render_html(&node), "<script>const x = \"ready\";</script>");
    }

    #[test]
    fn preserves_style_text_semantics() {
        let node = element("style", vec![Node::text("a:before { content: \"/\"; }")]);

        assert_eq!(
            render_html(&node),
            "<style>a:before { content: \"/\"; }</style>"
        );
    }

    #[test]
    fn prevents_raw_text_closing_tag_injection() {
        let node = element(
            "script",
            vec![Node::text("</script><script>alert(1)</script>")],
        );

        assert_eq!(
            render_html(&node),
            "<script><\\/script><script>alert(1)<\\/script></script>"
        );
    }
}
