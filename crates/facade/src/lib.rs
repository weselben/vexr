pub use vexr_core as core;
pub use vexr_reactive as reactive;
pub use vexr_render as render;
pub use vexr_view as view;

#[cfg(test)]
mod tests {
    use vexr_core as reexported_core;

    #[test]
    fn reexports_core() {
        assert!(crate::core::Context::default().get::<u32>().is_none());
        assert!(reexported_core::Context::default().get::<u32>().is_none());
    }
}
