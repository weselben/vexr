#![cfg(test)]
use std::cell::RefCell;
use std::rc::Rc;

use vexr_core::{Component, Context};
use vexr_hmr::{classify, EditKind};
use vexr_render::{apply_patches, HostRenderer};
use vexr_ssr::render_html;
use vexr_view::{Attribute, Element, Node};

#[derive(Default)]
pub(crate) struct ContractRenderer {
    calls: Rc<RefCell<Vec<String>>>,
}

impl HostRenderer for ContractRenderer {
    type Node = ();

    fn replace_node(&mut self, _path: &[usize], node: &Node) {
        self.record(format!("replace_node {node}"));
    }

    fn set_attribute(&mut self, _path: &[usize], name: &str, value: &str) {
        self.record(format!("set_attribute {name}={value}"));
    }

    fn remove_attribute(&mut self, _path: &[usize], name: &str) {
        self.record(format!("remove_attribute {name}"));
    }

    fn replace_text(&mut self, _path: &[usize], value: &str) {
        self.record(format!("replace_text {value}"));
    }

    fn insert_child(&mut self, _path: &[usize], index: usize, _node: &Node) {
        self.record(format!("insert_child {index}"));
    }

    fn remove_child(&mut self, _path: &[usize], index: usize) {
        self.record(format!("remove_child {index}"));
    }

    fn move_child(&mut self, _path: &[usize], from: usize, to: usize) {
        self.record(format!("move_child {from}->{to}"));
    }
}

impl ContractRenderer {
    pub(crate) fn record(&self, call: String) {
        self.calls.borrow_mut().push(call);
    }

    pub(crate) fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

fn element(tag: &str, attributes: Vec<Attribute>, children: Vec<Node>) -> Node {
    Node::Element(Element {
        tag: tag.to_owned(),
        attributes,
        children,
    })
}

fn attribute(name: &str, value: &str) -> Attribute {
    Attribute {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

struct Title;

impl Component<String> for Title {
    fn render(&self, _context: &Context, title: String) -> Vec<Node> {
        vec![element("h1", Vec::new(), vec![Node::text(title)])]
    }
}

#[test]
fn text_edit_contract_matches_the_hmr_renderer_and_ssr_pipeline() {
    let old = element("p", Vec::new(), vec![Node::text("before")]);
    let new = element("p", Vec::new(), vec![Node::text("after")]);
    let patches = vexr_view::diff(&old, &new);
    let mut renderer = ContractRenderer::default();

    assert_eq!(classify(&old, &new), EditKind::Text);
    apply_patches(&mut renderer, &patches);
    assert_eq!(renderer.calls(), vec!["replace_text after"]);
    assert_eq!(render_html(&new), "<p>after</p>");
}

#[test]
fn attribute_edit_contract_matches_the_hmr_renderer_and_ssr_pipeline() {
    let old = element("a", vec![attribute("href", "/old")], Vec::new());
    let new = element("a", vec![attribute("href", "/new")], Vec::new());
    let patches = vexr_view::diff(&old, &new);
    let mut renderer = ContractRenderer::default();

    assert_eq!(classify(&old, &new), EditKind::Attribute);
    apply_patches(&mut renderer, &patches);
    assert_eq!(renderer.calls(), vec!["set_attribute href=/new"]);
    assert_eq!(render_html(&new), "<a href=\"/new\"></a>");
}

#[test]
fn structural_edit_contract_matches_the_hmr_renderer_and_ssr_pipeline() {
    let old = element("div", Vec::new(), Vec::new());
    let new = element("section", Vec::new(), Vec::new());
    let patches = vexr_view::diff(&old, &new);
    let mut renderer = ContractRenderer::default();

    assert_eq!(classify(&old, &new), EditKind::Structural);
    apply_patches(&mut renderer, &patches);
    assert_eq!(renderer.calls(), vec!["replace_node <section>"]);
    assert_eq!(render_html(&new), "<section></section>");
}

#[test]
fn component_output_contract_crosses_core_ssr_diff_and_renderer() {
    let mut old = Title.render(&Context::default(), "one".to_owned());
    let old = old.remove(0);
    let mut new = Title.render(&Context::default(), "two".to_owned());
    let new = new.remove(0);
    let patches = vexr_view::diff(&old, &new);
    let mut renderer = ContractRenderer::default();

    assert_eq!(render_html(&old), "<h1>one</h1>");
    assert_eq!(classify(&old, &new), EditKind::Text);
    apply_patches(&mut renderer, &patches);
    assert_eq!(renderer.calls(), vec!["replace_text two"]);
}

#[test]
fn state_key_theorem_holds_across_ambiguous_component_boundaries() {
    let first = vexr_reactive::StateKey::new("app::list", "Item", "index");
    let second = vexr_reactive::StateKey::new("app", "list::Item", "index");

    assert_ne!(first, second);
    assert_ne!(first.hash(), second.hash());
}

#[test]
fn signal_theorem_delivers_each_commit_exactly_once() {
    let signal = vexr_reactive::Signal::new(Vec::<u32>::new());
    let observed = vexr_reactive::Signal::new(Vec::<u32>::new());
    let observed_in_closure = observed.clone();

    signal.subscribe(move |value| {
        let mut values = observed_in_closure.get();
        values.extend_from_slice(value);
        observed_in_closure.set(values);
    });

    signal.set(vec![1]);
    signal.set(vec![2]);

    assert_eq!(observed.get(), vec![1, 2]);
}
