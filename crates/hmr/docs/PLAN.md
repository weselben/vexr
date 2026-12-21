# Vexr HMR Plan

## Goal

Build a Rust-native HMR abstraction for Vexr that matches the practical behavior
developers expect from JS/TS React or Nuxt HMR, while staying independent of the
JavaScript package ecosystem.

## Non-goals

- No npm in the core runtime.
- No compatibility with webpack, Vite, Next, or Nuxt internals.
- No dependency on JavaScript tooling for the core HMR path.
- No complete React compatibility.

## Core concepts

1. **Module graph**
   - Source files become explicit HMR modules.
   - Modules declare imports, exports, and reload capabilities.
   - The graph drives invalidation and patch propagation.

2. **Patch boundaries**
   - Style-only patch
   - Text/template patch
   - Component function patch
   - Module-level state patch
   - Full page reload

3. **State preservation**
   - Component state is preserved whenever possible.
   - Module-level state is preserved only when explicitly safe.
   - Unsafe state changes trigger a controlled reload.

4. **HMR protocol**
   - Discover
   - Invalidate
   - Patch
   - Accept
   - Reject
   - Rollback
   - Reload

5. **Error handling**
   - Compile errors produce a structured error overlay.
   - Runtime errors roll back the last accepted patch.
   - Rollback failure triggers a full reload.

## Build pipeline

1. File watcher detects an edit.
2. Compiler classifies the change.
3. Module graph is invalidated locally.
4. Patch is compiled and emitted.
5. Runtime applies patch.
6. State is migrated or restored.
7. Runtime reports success, rejection, or required reload.

## Architecture layers

- `hmr-core`: patch model, module graph, state migration rules.
- `hmr-protocol`: message schema and transport contract.
- `hmr-build`: watcher, compiler hooks, patch emitter.
- `hmr-runtime`: browser/runtime-side patch application.

## Test strategy

1. Pure Rust unit tests for module graph and patch classification.
2. Protocol tests for message sequencing.
3. Browser tests for DOM, state, and rollback behavior.
4. Differential tests inspired by React/Vite/Nuxt HMR expectations.

## First milestone

Implement the core HMR model in Rust:

- Module identity
- Module graph
- Change classification
- Patch types
- State-preservation rules
- Protocol event schema

No CLI, no browser integration, no framework integration yet.

## Research takeaways

- Vite teaches us the module-level HMR API shape.
- Webpack teaches us invalidation propagation through the module graph.
- React Fast Refresh teaches us component-level state preservation.
- Laravel shows a backend framework can simply reuse Vite HMR.
- Leptos proves Rust UI HMR can work by diffing view templates and emitting DOM patches.
- `hot-lib-reloader` is useful for native Rust apps, but not for browser UI.
- crates.io already has `hmr`, so Vexr uses `vexr-hmr` as the package name.

Vexr's HMR should therefore be:
- **Template-first** for cheap view updates.
- **Function-aware** for logic-only changes through indirect calls.
- **Graph-based** for invalidation propagation.
- **Contract-driven** so SSR and WASM runtimes share the same rules.
