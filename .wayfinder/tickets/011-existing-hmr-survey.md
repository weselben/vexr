---
title: "Existing HMR Survey"
status: closed
labels: [wayfinder:research]
assignee: "agent"
---

## Question

How do existing JavaScript/TypeScript and non-JS frameworks implement hot module reloading, and which parts should Vexr adopt?

## Resolution

- Vite HMR uses `import.meta.hot` boundaries with `accept`, `dispose`, `prune`, `invalidate`, and custom events.
- Webpack HMR tracks parent/child modules and bubbles invalidation until an accepting boundary or the entry point.
- React Fast Refresh preserves component state when the component signature stays stable and invalidates modules on incompatible export changes.
- Laravel uses Vite HMR through its `@vite` directive; PHP itself is not the HMR runtime.
- In Rust, `leptos_hot_reload` diffs view macros and emits DOM patch instructions.
- `hot-lib-reloader` reloads native Rust dylib functions but is not browser-UI oriented.
- `hmr` on crates.io reloads file-backed data modules, not UI components.

Vexr should combine:
1. Leptos-style view diffing.
2. Vite/webpack-style module graph and invalidation.
3. React-style component state preservation.
4. A stable patch/contract layer so later WASM or SSR runtimes can plug in.
