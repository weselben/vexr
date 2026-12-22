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

fn contains_element(node: &Handle, tag: &str) -> bool {
    let mut children = node.children.borrow().iter().cloned().collect::<Vec<_>>();
    while let Some(child) = children.pop() {
        if let NodeData::Element { name, .. } = &child.data {
            let local_name: &str = name.local.as_ref();
            if local_name == tag {
                return true;
            }
        }

        children.extend(child.children.borrow().iter().cloned());
    }
    false
}

fn parsed_document(html: String) -> RcDom {
    parse_document(RcDom::default(), ParseOpts::default()).one(html)
}

fn count_elements(node: &Handle, tag: &str) -> usize {
    let mut count = 0;
    let children = node.children.borrow().iter().cloned().collect::<Vec<_>>();
    for child in children {
        if let NodeData::Element { name, .. } = &child.data {
            let local_name: &str = name.local.as_ref();
            if local_name == tag {
                count += 1;
            }
        }

        count += count_elements(&child, tag);
    }

    count
}

fn first_element(node: &Handle, tag: &str) -> Option<Handle> {
    let children = node.children.borrow().iter().cloned().collect::<Vec<_>>();
    for child in children {
        if let NodeData::Element { name, .. } = &child.data {
            let local_name: &str = name.local.as_ref();
            if local_name == tag {
                return Some(child.clone());
            }
        }

        if let Some(found) = first_element(&child, tag) {
            return Some(found);
        }
    }

    None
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

#[test]
fn duplicate_annotation_xml_encoding_uses_the_first_attribute() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let annotation = element(
        "annotation-xml",
        vec![
            Attribute {
                name: "encoding".to_owned(),
                value: "application/xml".to_owned(),
            },
            Attribute {
                name: "encoding".to_owned(),
                value: "text/html".to_owned(),
            },
        ],
        vec![script],
    );
    let html = render_html(&element("math", Vec::new(), vec![annotation]));

    assert!(html.contains("&lt;img"));
    assert!(!contains_element(&parsed_document(html).document, "img"));
}

#[test]
fn mathml_text_integration_children_keep_the_mathml_namespace() {
    let img = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let mglyph = element(
        "mglyph",
        Vec::new(),
        vec![element("style", Vec::new(), vec![img])],
    );
    let html = render_html(&element(
        "math",
        Vec::new(),
        vec![element("mtext", Vec::new(), vec![mglyph])],
    ));

    assert!(html.contains("&lt;img"));
    assert!(!contains_element(&parsed_document(html).document, "img"));
}

#[test]
fn mathml_text_integration_children_keep_malignmark_mathml_namespace() {
    let img = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let malignmark = element(
        "malignmark",
        Vec::new(),
        vec![element("style", Vec::new(), vec![img])],
    );
    let html = render_html(&element(
        "math",
        Vec::new(),
        vec![element("mtext", Vec::new(), vec![malignmark])],
    ));

    assert!(html.contains("&lt;img"));
    assert!(!contains_element(&parsed_document(html).document, "img"));
}

#[test]
fn dom_traversal_helper_finds_nested_elements() {
    let html = render_html(&element(
        "div",
        Vec::new(),
        vec![element(
            "span",
            Vec::new(),
            vec![element("img", Vec::new(), Vec::new())],
        )],
    ));

    assert!(contains_element(&parsed_document(html).document, "img"));
}

#[test]
fn nested_svg_inside_svg_integration_point_stays_svg() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let nested_svg = element("svg", Vec::new(), vec![script]);
    let html = render_html(&element(
        "svg",
        Vec::new(),
        vec![element("foreignObject", Vec::new(), vec![nested_svg])],
    ));

    assert!(html.contains("&lt;img"));
    assert!(!contains_element(&parsed_document(html).document, "img"));
}

#[test]
fn mglyph_inside_svg_integration_point_uses_html_parsing() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let mglyph = element("mglyph", Vec::new(), vec![script]);
    let html = render_html(&element(
        "svg",
        Vec::new(),
        vec![element("foreignObject", Vec::new(), vec![mglyph])],
    ));

    assert!(html.contains("<img"));
}

#[test]
fn html_encoded_annotation_xml_has_no_mathml_text_exception() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let mglyph = element("mglyph", Vec::new(), vec![script]);
    let annotation = element(
        "annotation-xml",
        vec![Attribute {
            name: "encoding".to_owned(),
            value: "text/html".to_owned(),
        }],
        vec![mglyph],
    );
    let html = render_html(&element("math", Vec::new(), vec![annotation]));

    assert!(html.contains("<img"));
}

#[test]
fn plain_annotation_xml_enters_svg_for_child_svg() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let nested_svg = element(
        "svg",
        Vec::new(),
        vec![element("foreignObject", Vec::new(), vec![script])],
    );
    let annotation = element(
        "annotation-xml",
        vec![Attribute {
            name: "encoding".to_owned(),
            value: "application/xml".to_owned(),
        }],
        vec![nested_svg],
    );
    let html = render_html(&element("math", Vec::new(), vec![annotation]));

    assert!(html.contains("<img"));
}

#[test]
fn svg_inside_mathml_text_integration_point_stays_svg() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("<img src=x onerror=alert(1)>")],
    );
    let nested_svg = element("svg", Vec::new(), vec![script]);
    let html = render_html(&element(
        "math",
        Vec::new(),
        vec![element("mtext", Vec::new(), vec![nested_svg])],
    ));

    assert!(html.contains("&lt;img"));
    assert!(!contains_element(&parsed_document(html).document, "img"));
}

#[test]
fn html_breakout_inside_nested_svg_enters_html_namespace() {
    let script = element(
        "script",
        Vec::new(),
        vec![Node::text("const x = \"ready\";")],
    );
    let div = element("div", Vec::new(), vec![script]);
    let nested_svg = element("svg", Vec::new(), vec![div]);
    let html = render_html(&element(
        "svg",
        Vec::new(),
        vec![element("foreignObject", Vec::new(), vec![nested_svg])],
    ));

    assert!(html.contains("<div><script>const x = \"ready\";</script></div>"));
    let dom = parsed_document(html);
    assert!(first_element(&dom.document, "div").is_some());
    assert!(first_element(&dom.document, "script").is_some());
}

#[test]
fn foreign_content_breakout_void_elements_render_once() {
    let html = render_html(&element(
        "svg",
        Vec::new(),
        vec![element("br", Vec::new(), Vec::new())],
    ));

    assert_eq!(html, "<svg><br></svg>");
    assert_eq!(count_elements(&parsed_document(html).document, "br"), 1);
}

#[test]
fn newline_sensitive_elements_preserve_leading_newlines() {
    for tag in ["textarea", "pre", "listing"] {
        let node = element(tag, Vec::new(), vec![Node::text("\nhello")]);
        let html = render_html(&node);

        assert_eq!(html, format!("<{tag}>\n\nhello</{tag}>"));
        assert!(first_element(&parsed_document(html).document, tag).is_some());
    }
}

#[test]
fn speculationrules_script_payload_stays_valid_json() {
    let script = element(
        "script",
        vec![Attribute {
            name: "type".to_owned(),
            value: "speculationrules".to_owned(),
        }],
        vec![Node::text(
            r#"{"prefetch":[{"source":"list","urls":["/<!--<script>"]}]}"#,
        )],
    );
    let html = render_html(&element("div", Vec::new(), vec![script]));

    let parsed = parsed_document(html);
    let script = first_element(&parsed.document, "script").expect("script element");
    let payload = text_content(&script);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&payload).unwrap(),
        serde_json::json!({
            "prefetch": [{"source": "list", "urls": ["/<!--<script>"]}]
        })
    );
}
