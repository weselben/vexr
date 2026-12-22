use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use view::Node;

#[derive(Default)]
struct ContractRenderer {
    calls: Rc<RefCell<Vec<String>>>,
}

impl render::HostRenderer for ContractRenderer {
    type Node = ();

    fn replace_node(&mut self, _path: &[usize], _node: &Node) {
        self.calls.borrow_mut().push("replace_node".to_owned());
    }

    fn set_attribute(&mut self, _path: &[usize], name: &str, value: &str) {
        self.calls
            .borrow_mut()
            .push(format!("set_attribute {name}={value}"));
    }

    fn remove_attribute(&mut self, _path: &[usize], name: &str) {
        self.calls
            .borrow_mut()
            .push(format!("remove_attribute {name}"));
    }

    fn replace_text(&mut self, _path: &[usize], value: &str) {
        self.calls
            .borrow_mut()
            .push(format!("replace_text {value}"));
    }

    fn insert_child(&mut self, _path: &[usize], index: usize, _node: &Node) {
        self.calls
            .borrow_mut()
            .push(format!("insert_child {index}"));
    }

    fn remove_child(&mut self, _path: &[usize], index: usize) {
        self.calls
            .borrow_mut()
            .push(format!("remove_child {index}"));
    }

    fn move_child(&mut self, _path: &[usize], from: usize, to: usize) {
        self.calls
            .borrow_mut()
            .push(format!("move_child {from}->{to}"));
    }
}

#[test]
fn facade_contract_reexports_the_runtime_modules() {
    let mut context = core::Context::default();
    context.provide(7_u32);
    let signal = reactive::Signal::new(7_u32);

    assert_eq!(context.get::<u32>(), Some(&7));
    assert_eq!(signal.get(), 7);

    let mut renderer = ContractRenderer::default();
    render::apply_patches(&mut renderer, &[]);
    assert!(renderer.calls.borrow().is_empty());
}
