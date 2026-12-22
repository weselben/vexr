use vexr_view::{diff, Attribute, Element, Node, Patch};

#[test]
fn node_contract_preserves_constructed_ir() {
    let node = Node::Element(Element {
        tag: "button".to_owned(),
        attributes: vec![Attribute {
            name: "disabled".to_owned(),
            value: "".to_owned(),
        }],
        children: vec![Node::text("Save")],
    });

    assert_eq!(format!("{node}"), "<button>");
    assert_eq!(
        node,
        Node::Element(Element {
            tag: "button".to_owned(),
            attributes: vec![Attribute {
                name: "disabled".to_owned(),
                value: "".to_owned(),
            }],
            children: vec![Node::text("Save")],
        })
    );
}

#[test]
fn diff_contract_removes_trailing_children() {
    let old = Node::Element(Element {
        tag: "ul".to_owned(),
        attributes: Vec::new(),
        children: vec![Node::text("one"), Node::text("two"), Node::text("three")],
    });
    let new = Node::Element(Element {
        tag: "ul".to_owned(),
        attributes: Vec::new(),
        children: vec![Node::text("one")],
    });

    assert_eq!(
        diff(&old, &new),
        vec![
            Patch::RemoveChild {
                path: Vec::new(),
                index: 2,
            },
            Patch::RemoveChild {
                path: Vec::new(),
                index: 1,
            },
        ]
    );
}
