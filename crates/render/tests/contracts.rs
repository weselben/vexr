use std::cell::RefCell;
use std::rc::Rc;

use vexr_render::{apply_patches, HostRenderer};
use vexr_view::{Attribute, Node, Patch};

#[derive(Default)]
struct RecordingRenderer {
    calls: Rc<RefCell<Vec<String>>>,
}

impl HostRenderer for RecordingRenderer {
    type Node = ();

    fn replace_node(&mut self, path: &[usize], _node: &Node) {
        self.calls
            .borrow_mut()
            .push(format!("replace_node {path:?}"));
    }

    fn set_attribute(&mut self, path: &[usize], name: &str, value: &str) {
        self.calls
            .borrow_mut()
            .push(format!("set_attribute {path:?} {name}={value}"));
    }

    fn remove_attribute(&mut self, path: &[usize], name: &str) {
        self.calls
            .borrow_mut()
            .push(format!("remove_attribute {path:?} {name}"));
    }

    fn replace_text(&mut self, path: &[usize], value: &str) {
        self.calls
            .borrow_mut()
            .push(format!("replace_text {path:?} {value}"));
    }

    fn insert_child(&mut self, path: &[usize], index: usize, _node: &Node) {
        self.calls
            .borrow_mut()
            .push(format!("insert_child {path:?} {index}"));
    }

    fn remove_child(&mut self, path: &[usize], index: usize) {
        self.calls
            .borrow_mut()
            .push(format!("remove_child {path:?} {index}"));
    }

    fn move_child(&mut self, path: &[usize], from: usize, to: usize) {
        self.calls
            .borrow_mut()
            .push(format!("move_child {path:?} {from}->{to}"));
    }
}

#[test]
fn renderer_contract_is_a_no_op_for_empty_patches() {
    let mut renderer = RecordingRenderer::default();

    apply_patches(&mut renderer, &[]);

    assert!(renderer.calls.borrow().is_empty());
}

#[test]
fn renderer_contract_forwards_paths_and_values() {
    let patches = vec![
        Patch::ReplaceNode {
            path: vec![1],
            node: Node::element("div"),
        },
        Patch::SetAttribute {
            path: vec![1],
            attribute: Attribute {
                name: "class".to_owned(),
                value: "active".to_owned(),
            },
        },
    ];
    let mut renderer = RecordingRenderer::default();

    apply_patches(&mut renderer, &patches);

    assert_eq!(
        *renderer.calls.borrow(),
        vec![
            "replace_node [1]".to_owned(),
            "set_attribute [1] class=active".to_owned(),
        ]
    );
}
