pub use vexr_core as core;
pub use vexr_reactive as reactive;
pub use vexr_render as render;
pub use vexr_view as view;

#[cfg(test)]
#[path = "lib.contract.rs"]
mod contract;
