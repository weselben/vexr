This project is Vexr — a Rust-first, component-oriented UI framework monorepo.

## Core Principles

### Keep It Simple

Keep files small and abstractions local.

Do not add layers until a repeated pattern clearly justifies them.

Do not introduce custom test-file formats or sidecar conventions.

Prefer explicit, boring Rust over clever macros and indirection.

### React/Nuxt-Level DX

Design the user-facing API around the comfort model of React and Nuxt:

- Component-first composition.
- Predictable state and rendering semantics.
- Minimal ceremony for common application flows.
- Sensible defaults so most users rarely configure anything.

Do not copy JavaScript names or runtime behavior blindly. Translate the intent into safe, idiomatic Rust APIs.

### Server and Application Stability

The server path is a first-class target.

Design for steady resource usage:

- Avoid per-request allocations that scale with unused payload.
- Prefer bounded work, backpressure, and cancellation.
- Keep HMR updates incremental and classified before they touch the host.
- Avoid global rebuilds for text, attributes, or small structural changes.
- Keep render, hydration, and HMR paths measurable.

### Rust-Native Engineering

- Use idiomatic Rust APIs.
- Keep workspace code `unsafe`-free; the workspace lint forbids `unsafe_code`.
- Keep dependencies small and purposeful.
- Pin external sources to releases or reviewed commits when vendoring.
- Do not depend on Node, npm, or Bun in the runtime.
- Use WASM only for web targets where the browser boundary requires it.

## Implementation Guidance

When changing runtime behavior:

- Preserve stable public APIs unless the change is intentional and documented.
- Keep component state, rendering, patching, and HMR responsibilities separate.
- Avoid leaking implementation details through the `vexr` facade.
- Add or update tests for behavior changes.

## Test Conventions

Use standard Rust test placement:

- Inline `#[cfg(test)] mod tests` for private behavior and internal invariants.
- `crates/<crate>/tests/contracts.rs` for public per-crate contracts.
- `crates/facade/tests/contracts.rs` for cross-crate runtime contracts.
- Do not create `.contract.rs`, `*_test.rs`, or custom sidecar formats.

Keep tests focused on observable behavior, not implementation trivia.

## Documentation

Documentation in `docs/` is Mintlify based.

Keep documentation concise, practical, and user-focused. Prefer short runnable examples over long architecture essays.

## Planning

Keep planning and decisions in GitHub issues, not local planning files.

## Commit and PR Format

Use Conventional Commits for commit subjects and PR titles:

```text
type(scope): short summary
```

Allowed types: `feat`, `fix`, `perf`, `docs`, `refactor`, `test`, `build`, `ci`, `chore`, `revert`

Do not state that a PR or commit was co-authored by an AI assistant. Keep PR descriptions concise. Do not write a commit description unless it contains essential information for the reviewer.

## Pull Request Guidance

Before opening a PR:

- Ensure `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass.
- Keep the change focused.
- Explain the user-visible impact.
- Update tests and documentation for behavior changes.
