---
title: "HMR Architecture"
status: open
labels: [wayfinder:research, wayfinder:prototype]
assignee: "unassigned"
depends_on: [MVP Scope]
---

## Question

What is the most practical HMR architecture for Vexr? The answer must compare
incremental Rust/WASM compilation, component-level reload bundles, an
interpreted or hybrid runtime path, and full-page reload fallback. It must
define how application state is preserved, what kinds of edits trigger a hot
reload, and what the target edit-to-visible-result latency is.
