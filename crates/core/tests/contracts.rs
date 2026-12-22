use vexr_core::{Component, Context};
use vexr_view::Node;

struct ContractComponent;

impl Component<u32> for ContractComponent {
    fn render(&self, context: &Context, value: u32) -> Vec<Node> {
        let divisor = context.get::<u32>().copied().unwrap_or(0);
        vec![Node::text(format!("{value}/{divisor}"))]
    }
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn contract_components_are_send_and_sync() {
    assert_send_sync::<ContractComponent>();
}

#[test]
fn context_contract_uses_the_requested_type() {
    let mut context = Context::default();
    context.provide(2_u32);

    assert_eq!(
        ContractComponent.render(&context, 10),
        vec![Node::text("10/2")]
    );
}
