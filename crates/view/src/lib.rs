use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
    Fragment(Vec<Node>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub tag: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Patch {
    ReplaceNode {
        path: Vec<usize>,
        node: Node,
    },
    SetAttribute {
        path: Vec<usize>,
        attribute: Attribute,
    },
    RemoveAttribute {
        path: Vec<usize>,
        name: String,
    },
    ReplaceText {
        path: Vec<usize>,
        value: String,
    },
    InsertChild {
        path: Vec<usize>,
        index: usize,
        node: Node,
    },
    RemoveChild {
        path: Vec<usize>,
        index: usize,
    },
    MoveChild {
        path: Vec<usize>,
        from: usize,
        to: usize,
    },
}

impl Node {
    pub fn element(tag: impl Into<String>) -> Self {
        Self::Element(Element {
            tag: tag.into(),
            attributes: Vec::new(),
            children: Vec::new(),
        })
    }

    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    pub fn fragment(children: Vec<Node>) -> Self {
        Self::Fragment(children)
    }
}

impl fmt::Display for Node {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Element(element) => write!(formatter, "<{}>", element.tag),
            Self::Text(value) => write!(formatter, "{value}"),
            Self::Fragment(_) => write!(formatter, "<fragment>"),
        }
    }
}

pub fn diff(old: &Node, new: &Node) -> Vec<Patch> {
    let mut patches = Vec::new();
    diff_node(old, new, Vec::new(), &mut patches);
    patches
}

fn diff_node(old: &Node, new: &Node, path: Vec<usize>, patches: &mut Vec<Patch>) {
    match (old, new) {
        (Node::Text(old_value), Node::Text(new_value)) if old_value != new_value => {
            patches.push(Patch::ReplaceText {
                path,
                value: new_value.clone(),
            });
        }
        (Node::Element(old_element), Node::Element(new_element))
            if old_element.tag == new_element.tag =>
        {
            diff_attributes(old_element, new_element, &path, patches);
            diff_children(&old_element.children, &new_element.children, path, patches);
        }
        _ if old != new => {
            patches.push(Patch::ReplaceNode {
                path,
                node: new.clone(),
            });
        }
        _ => {}
    }
}

fn diff_attributes(old: &Element, new: &Element, path: &[usize], patches: &mut Vec<Patch>) {
    for attribute in &new.attributes {
        let old_value = old
            .attributes
            .iter()
            .find(|candidate| candidate.name == attribute.name)
            .map(|candidate| &candidate.value);

        if old_value != Some(&attribute.value) {
            patches.push(Patch::SetAttribute {
                path: path.to_vec(),
                attribute: attribute.clone(),
            });
        }
    }

    for attribute in &old.attributes {
        if !new
            .attributes
            .iter()
            .any(|candidate| candidate.name == attribute.name)
        {
            patches.push(Patch::RemoveAttribute {
                path: path.to_vec(),
                name: attribute.name.clone(),
            });
        }
    }
}

fn diff_children(old: &[Node], new: &[Node], path: Vec<usize>, patches: &mut Vec<Patch>) {
    let shared = old.len().min(new.len());

    for index in 0..shared {
        let mut child_path = path.clone();
        child_path.push(index);
        diff_node(&old[index], &new[index], child_path, patches);
    }

    for index in (shared..old.len()).rev() {
        patches.push(Patch::RemoveChild {
            path: path.clone(),
            index,
        });
    }

    for (index, node) in new.iter().enumerate().skip(shared) {
        patches.push(Patch::InsertChild {
            path: path.clone(),
            index,
            node: node.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(tag: &str, children: Vec<Node>) -> Node {
        Node::Element(Element {
            tag: tag.to_owned(),
            attributes: Vec::new(),
            children,
        })
    }

    #[test]
    fn detects_text_change() {
        let patches = diff(&Node::text("old"), &Node::text("new"));

        assert_eq!(
            patches,
            vec![Patch::ReplaceText {
                path: Vec::new(),
                value: "new".to_owned(),
            }]
        );
    }

    #[test]
    fn detects_child_insertion() {
        let old = element("ul", Vec::new());
        let new = element("ul", vec![Node::text("one")]);
        let patches = diff(&old, &new);

        assert_eq!(
            patches,
            vec![Patch::InsertChild {
                path: Vec::new(),
                index: 0,
                node: Node::text("one"),
            }]
        );
    }

    #[test]
    fn detects_attribute_changes_and_removals() {
        let old = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![
                Attribute {
                    name: "class".to_owned(),
                    value: "one".to_owned(),
                },
                Attribute {
                    name: "hidden".to_owned(),
                    value: "".to_owned(),
                },
            ],
            children: Vec::new(),
        });
        let new = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![Attribute {
                name: "class".to_owned(),
                value: "two".to_owned(),
            }],
            children: Vec::new(),
        });
        let patches = diff(&old, &new);

        assert_eq!(
            patches,
            vec![
                Patch::SetAttribute {
                    path: Vec::new(),
                    attribute: Attribute {
                        name: "class".to_owned(),
                        value: "two".to_owned(),
                    },
                },
                Patch::RemoveAttribute {
                    path: Vec::new(),
                    name: "hidden".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn replaces_incompatible_roots() {
        let patches = diff(&Node::text("old"), &Node::element("div"));

        assert_eq!(
            patches,
            vec![Patch::ReplaceNode {
                path: Vec::new(),
                node: Node::element("div"),
            }]
        );
    }
}
