use html5ever::tendril::TendrilSink;
use html5ever::{parse_document, ParseOpts};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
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

fn element_children(node: &Handle) -> Vec<(String, Handle)> {
    node.children
        .borrow()
        .iter()
        .filter_map(|child| match &child.data {
            NodeData::Element { name, .. } => {
                let local_name: &str = name.local.as_ref();
                Some((local_name.to_owned(), child.clone()))
            }
            _ => None,
        })
        .collect()
}

fn element_child(node: &Handle, tag: &str) -> Handle {
    element_children(node)
        .into_iter()
        .find(|(name, _)| name == tag)
        .map(|(_, node)| node)
        .expect("element child")
}

fn text_content(node: &Handle) -> String {
    node.children
        .borrow()
        .iter()
        .filter_map(|child| match &child.data {
            NodeData::Text { contents } => Some(contents.borrow().to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn json_script_payload_and_following_sibling_survive_html_parsing() {
    let script = Node::Element(Element {
        tag: "script".to_owned(),
        attributes: vec![Attribute {
            name: "type".to_owned(),
            value: "application/json".to_owned(),
        }],
        children: vec![Node::text(r#"{"x":"<!--<script>"}"#)],
    });
    let node = element(
        "div",
        Vec::new(),
        vec![script, element("p", Vec::new(), vec![Node::text("after")])],
    );
    let html = render_html(&node);

    let dom = parse_document(RcDom::default(), ParseOpts::default()).one(html);
    eprintln!("{:?}", dom.errors.borrow());
    let html = element_child(&dom.document, "html");
    let body = element_child(&html, "body");
    let div = element_child(&body, "div");
    let children = element_children(&div);
    let tags: Vec<String> = children.iter().map(|(tag, _)| tag.to_owned()).collect();
    assert_eq!(tags, ["script", "p"]);

    let script = &children[0].1;
    let payload = text_content(script);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&payload).unwrap(),
        serde_json::json!({"x": "<!--<script>"})
    );
}
