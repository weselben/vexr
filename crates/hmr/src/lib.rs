use vexr_view::{Node, Patch};

#[derive(Clone, Debug, PartialEq)]
pub enum EditKind {
    Static,
    Text,
    Attribute,
    Structural,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Envelope {
    pub version: u32,
    pub patches: Vec<Patch>,
}

pub fn classify(old: &Node, new: &Node) -> EditKind {
    let patches = vexr_view::diff(old, new);

    if patches.is_empty() {
        return EditKind::Static;
    }

    if patches.iter().any(|patch| {
        matches!(
            patch,
            Patch::ReplaceNode { .. }
                | Patch::InsertChild { .. }
                | Patch::RemoveChild { .. }
                | Patch::MoveChild { .. }
        )
    }) {
        return EditKind::Structural;
    }

    if patches.iter().any(|patch| {
        matches!(
            patch,
            Patch::SetAttribute { .. } | Patch::RemoveAttribute { .. }
        )
    }) {
        return EditKind::Attribute;
    }

    EditKind::Text
}

#[cfg(test)]
#[path = "lib.contract.rs"]
mod contract;

#[cfg(test)]
mod tests {
    use super::*;
    use vexr_view::{Attribute, Element};

    fn element(tag: &str, attributes: Vec<Attribute>, children: Vec<Node>) -> Node {
        Node::Element(Element {
            tag: tag.to_owned(),
            attributes,
            children,
        })
    }

    #[test]
    fn static_edits_are_empty() {
        let old = Node::text("same");
        let new = Node::text("same");

        assert_eq!(classify(&old, &new), EditKind::Static);
    }

    #[test]
    fn text_edits_are_non_structural() {
        let old = Node::text("old");
        let new = Node::text("new");

        assert_eq!(classify(&old, &new), EditKind::Text);
    }

    #[test]
    fn attribute_edits_are_non_structural() {
        let old = element(
            "div",
            vec![Attribute {
                name: "class".to_owned(),
                value: "one".to_owned(),
            }],
            Vec::new(),
        );
        let new = element(
            "div",
            vec![Attribute {
                name: "class".to_owned(),
                value: "two".to_owned(),
            }],
            Vec::new(),
        );

        assert_eq!(classify(&old, &new), EditKind::Attribute);
    }

    #[test]
    fn structural_edits_are_remounts() {
        let old = element("div", Vec::new(), Vec::new());
        let new = element("span", Vec::new(), Vec::new());

        assert_eq!(classify(&old, &new), EditKind::Structural);
    }
}
