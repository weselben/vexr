use std::any::{Any, TypeId};
use std::collections::HashMap;

use vexr_view::Node;

pub trait Component<P>: Send + Sync + 'static {
    fn render(&self, context: &Context, props: P) -> Vec<Node>;
}

#[derive(Default)]
pub struct Context {
    values: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Context {
    pub fn provide<T: Send + Sync + 'static>(&mut self, value: T) {
        self.values.insert(TypeId::of::<T>(), Box::new(value));
    }

    pub fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.values
            .get(&TypeId::of::<T>())
            .and_then(|value| value.downcast_ref::<T>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vexr_view::Node;

    struct Counter;

    impl Component<u32> for Counter {
        fn render(&self, context: &Context, props: u32) -> Vec<Node> {
            let step = context.get::<u32>().copied().unwrap_or(1);
            vec![Node::text(format!("count: {}", props + step))]
        }
    }

    #[test]
    fn renders_from_context_and_props() {
        let mut context = Context::default();
        context.provide(2_u32);

        assert_eq!(Counter.render(&context, 3), vec![Node::text("count: 5")]);
    }

    #[test]
    fn falls_back_to_default_when_context_type_is_missing() {
        let context = Context::default();

        assert_eq!(Counter.render(&context, 3), vec![Node::text("count: 4")]);
    }
}
