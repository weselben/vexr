use vexr_hmr::{classify, EditKind, Envelope};
use vexr_view::{Attribute, Element, Node};

fn element(tag: &str, attributes: Vec<Attribute>, children: Vec<Node>) -> Node {
    Node::Element(Element {
        tag: tag.to_owned(),
        attributes,
        children,
    })
}

#[test]
fn classification_contract_treats_added_children_as_structural() {
    let old = element("p", Vec::new(), vec![Node::text("one")]);
    let new = element("p", Vec::new(), vec![Node::text("one"), Node::text("two")]);

    assert_eq!(classify(&old, &new), EditKind::Structural);
}

#[test]
fn envelope_contract_keeps_patches_with_the_edit_version() {
    let old = Node::text("old");
    let new = Node::text("new");
    let envelope = Envelope {
        version: 7,
        patches: vexr_view::diff(&old, &new),
    };

    assert_eq!(envelope.version, 7);
    assert_eq!(envelope.patches.len(), 1);
}

#[test]
fn attribute_contract_takes_priority_over_text_classification() {
    let old = element(
        "div",
        vec![Attribute {
            name: "class".to_owned(),
            value: "one".to_owned(),
        }],
        vec![Node::text("same")],
    );
    let new = element(
        "div",
        vec![Attribute {
            name: "class".to_owned(),
            value: "two".to_owned(),
        }],
        vec![Node::text("same")],
    );

    assert_eq!(classify(&old, &new), EditKind::Attribute);
}
