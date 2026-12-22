use vexr_view::{Node, Patch};

pub trait HostRenderer {
    type Node;

    fn replace_node(&mut self, path: &[usize], node: &Node);
    fn set_attribute(&mut self, path: &[usize], name: &str, value: &str);
    fn remove_attribute(&mut self, path: &[usize], name: &str);
    fn replace_text(&mut self, path: &[usize], value: &str);
    fn insert_child(&mut self, path: &[usize], index: usize, node: &Node);
    fn remove_child(&mut self, path: &[usize], index: usize);
    fn move_child(&mut self, path: &[usize], from: usize, to: usize);
}

pub fn apply_patches<R: HostRenderer>(renderer: &mut R, patches: &[Patch]) {
    for patch in patches {
        match patch {
            Patch::ReplaceNode { path, node } => renderer.replace_node(path, node),
            Patch::SetAttribute { path, attribute } => {
                renderer.set_attribute(path, &attribute.name, &attribute.value);
            }
            Patch::RemoveAttribute { path, name } => renderer.remove_attribute(path, name),
            Patch::ReplaceText { path, value } => renderer.replace_text(path, value),
            Patch::InsertChild { path, index, node } => renderer.insert_child(path, *index, node),
            Patch::RemoveChild { path, index } => renderer.remove_child(path, *index),
            Patch::MoveChild { path, from, to } => renderer.move_child(path, *from, *to),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use vexr_view::{Attribute, Node, Patch};

    #[derive(Default)]
    struct TestRenderer {
        log: Rc<RefCell<Vec<String>>>,
    }

    impl HostRenderer for TestRenderer {
        type Node = ();

        fn replace_node(&mut self, _path: &[usize], _node: &Node) {
            self.log.borrow_mut().push("replace_node".to_owned());
        }

        fn set_attribute(&mut self, _path: &[usize], name: &str, value: &str) {
            self.log
                .borrow_mut()
                .push(format!("set_attribute {name}={value}"));
        }

        fn remove_attribute(&mut self, _path: &[usize], _name: &str) {
            self.log.borrow_mut().push("remove_attribute".to_owned());
        }

        fn replace_text(&mut self, _path: &[usize], _value: &str) {
            self.log.borrow_mut().push("replace_text".to_owned());
        }

        fn insert_child(&mut self, _path: &[usize], _index: usize, _node: &Node) {
            self.log.borrow_mut().push("insert_child".to_owned());
        }

        fn remove_child(&mut self, _path: &[usize], _index: usize) {
            self.log.borrow_mut().push("remove_child".to_owned());
        }

        fn move_child(&mut self, _path: &[usize], _from: usize, _to: usize) {
            self.log.borrow_mut().push("move_child".to_owned());
        }
    }

    #[test]
    fn applies_patches_in_order() {
        let renderer = TestRenderer::default();
        let patches = vec![
            Patch::SetAttribute {
                path: Vec::new(),
                attribute: Attribute {
                    name: "class".to_owned(),
                    value: "active".to_owned(),
                },
            },
            Patch::ReplaceText {
                path: vec![0],
                value: "new".to_owned(),
            },
        ];
        let mut renderer = renderer;
        apply_patches(&mut renderer, &patches);

        assert_eq!(
            *renderer.log.borrow(),
            vec![
                "set_attribute class=active".to_owned(),
                "replace_text".to_owned(),
            ]
        );
    }

    #[test]
    fn applies_the_full_patch_contract_in_order() {
        let patches = vec![
            Patch::ReplaceNode {
                path: Vec::new(),
                node: Node::text("replacement"),
            },
            Patch::RemoveAttribute {
                path: Vec::new(),
                name: "hidden".to_owned(),
            },
            Patch::InsertChild {
                path: Vec::new(),
                index: 1,
                node: Node::text("inserted"),
            },
            Patch::RemoveChild {
                path: Vec::new(),
                index: 2,
            },
            Patch::MoveChild {
                path: Vec::new(),
                from: 0,
                to: 1,
            },
        ];
        let mut renderer = TestRenderer::default();

        apply_patches(&mut renderer, &patches);

        assert_eq!(
            *renderer.log.borrow(),
            vec![
                "replace_node".to_owned(),
                "remove_attribute".to_owned(),
                "insert_child".to_owned(),
                "remove_child".to_owned(),
                "move_child".to_owned(),
            ]
        );
    }
}
