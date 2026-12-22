use vexr::core::{Component, Context};
use vexr::reactive::{Signal, StateKey};
use vexr::render::{apply_patches, HostRenderer};
use vexr::view::{Attribute, Element, Node};
use vexr_hmr::{classify, EditKind};
use vexr_ssr::render_html;

#[derive(Default)]
struct RecordingRenderer {
    calls: Vec<String>,
}

impl HostRenderer for RecordingRenderer {
    type Node = ();

    fn replace_node(&mut self, _path: &[usize], _node: &Node) {
        self.calls.push("replace_node".to_owned());
    }

    fn set_attribute(&mut self, _path: &[usize], name: &str, value: &str) {
        self.calls.push(format!("set_attribute {name}={value}"));
    }

    fn remove_attribute(&mut self, _path: &[usize], name: &str) {
        self.calls.push(format!("remove_attribute {name}"));
    }

    fn replace_text(&mut self, _path: &[usize], value: &str) {
        self.calls.push(format!("replace_text {value}"));
    }

    fn insert_child(&mut self, _path: &[usize], index: usize, _node: &Node) {
        self.calls.push(format!("insert_child {index}"));
    }

    fn remove_child(&mut self, _path: &[usize], index: usize) {
        self.calls.push(format!("remove_child {index}"));
    }

    fn move_child(&mut self, _path: &[usize], from: usize, to: usize) {
        self.calls.push(format!("move_child {from}->{to}"));
    }
}

struct Title;

impl Component<String> for Title {
    fn render(&self, _context: &Context, title: String) -> Vec<Node> {
        vec![Node::Element(Element {
            tag: "h1".to_owned(),
            attributes: Vec::new(),
            children: vec![Node::text(title)],
        })]
    }
}

#[test]
fn component_output_flows_through_ssr_diff_hmr_and_host_renderer() {
    let old = Title
        .render(&Context::default(), "one".to_owned())
        .remove(0);
    let new = Title
        .render(&Context::default(), "two".to_owned())
        .remove(0);
    let patches = vexr::view::diff(&old, &new);
    let mut renderer = RecordingRenderer::default();

    assert_eq!(render_html(&old), "<h1>one</h1>");
    assert_eq!(classify(&old, &new), EditKind::Text);
    apply_patches(&mut renderer, &patches);

    assert_eq!(renderer.calls, vec!["replace_text two"]);
    assert_eq!(render_html(&new), "<h1>two</h1>");
}

#[test]
fn attribute_edits_flow_across_all_runtime_layers() {
    let old = Node::Element(Element {
        tag: "a".to_owned(),
        attributes: vec![Attribute {
            name: "href".to_owned(),
            value: "/old".to_owned(),
        }],
        children: Vec::new(),
    });
    let new = Node::Element(Element {
        tag: "a".to_owned(),
        attributes: vec![Attribute {
            name: "href".to_owned(),
            value: "/new".to_owned(),
        }],
        children: Vec::new(),
    });
    let patches = vexr::view::diff(&old, &new);
    let mut renderer = RecordingRenderer::default();

    assert_eq!(classify(&old, &new), EditKind::Attribute);
    apply_patches(&mut renderer, &patches);

    assert_eq!(renderer.calls, vec!["set_attribute href=/new"]);
    assert_eq!(render_html(&new), "<a href=\"/new\"></a>");
}

#[test]
fn reactive_state_is_stable_and_signals_are_delivered() {
    let state_key = StateKey::new("app::counter", "Counter", "count");
    let signal = Signal::new(0_u32);
    let observed = Signal::new(Vec::<u32>::new());
    let observed_in_closure = observed.clone();

    signal.subscribe(move |value| observed_in_closure.set(vec![**value]));
    signal.set(7);

    assert_eq!(state_key.to_string(), "app::counter::Counter::count");
    assert_eq!(observed.get(), vec![7]);
}
