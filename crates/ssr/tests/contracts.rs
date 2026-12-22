use vexr_ssr::render_html;
use vexr_view::{Attribute, Element, Node};

fn element(tag: &str, attributes: Vec<Attribute>, children: Vec<Node>) -> Node {
    Node::Element(Element {
        tag: tag.to_owned(),
        attributes,
        children,
    })
}

#[test]
fn ssr_contract_escapes_dynamic_text_and_attributes() {
    let node = element(
        "p",
        vec![Attribute {
            name: "title".to_owned(),
            value: "\"unsafe\"".to_owned(),
        }],
        vec![Node::text("<b>unsafe</b>")],
    );

    assert_eq!(
        render_html(&node),
        "<p title=\"&quot;unsafe&quot;\">&lt;b&gt;unsafe&lt;/b&gt;</p>"
    );
}

#[test]
fn ssr_contract_preserves_nested_element_structure() {
    let node = element(
        "main",
        Vec::new(),
        vec![
            element("header", Vec::new(), vec![Node::text("Vexr")]),
            element("p", Vec::new(), vec![Node::text("body")]),
        ],
    );

    assert_eq!(
        render_html(&node),
        "<main><header>Vexr</header><p>body</p></main>"
    );
}
