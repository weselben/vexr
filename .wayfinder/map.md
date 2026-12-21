---
title: "Vexr Wayfinder Map"
labels: [wayfinder:map]
status: open
---

## Destination

Produce the implementation-ready MVP specification for Vexr: a Rust-first,
React-like component framework with a working HMR path, a defined monorepo
layout, and a licensing model that allows public release.

## Notes

- Domain: Rust tooling, reactive UI, WASM/browser rendering, developer tooling.
- Working name: Vexr.
- License preference: MIT-style with an additional attribution/mention requirement. The exact tradeoff between pure OSI compatibility and enforceable visible attribution must be resolved.
- Wayfinder is planning-first. Tickets resolve decisions; implementation begins once the MVP route is clear.
- Use `grilling` and `domain-modeling` for scope decisions. Use `prototype` for HMR/API-shape questions.
- Local markdown tracker layout: this file is the map; child issues live in `.wayfinder/tickets/`.

## Decisions so far

- [Existing HMR Survey](011-existing-hmr-survey.md) — combine template diffing, module graph, component state preservation, and a shared patch contract.

## Not yet specified

- Whether Vexr builds on existing crates or implements its own core.
- The exact runtime/reconciliation model and ownership story.
- How state survives HMR and whether components are reloadable in isolation.
- The renderer contract for browser DOM, server HTML, and future native targets.
- Routing, data loading, mutations, and server/client boundary behavior.
- How TypeScript or plain JS interop fits into the Rust-first story.
- Build, cache, incremental compilation, and dev-server architecture.
- Component library, styling system, and docs strategy.
- Testing and benchmarking strategy for the framework and user applications.

## Out of scope

- Shipping a 1.0 product or production ecosystem.
- Replacing npm, pip, or Cargo.
- Desktop or mobile rendering in the MVP.
- Building a general-purpose component library before the core framework is decided.
- Full React compatibility as a goal.
