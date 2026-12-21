---
title: "Dev Server And DX"
status: open
labels: [wayfinder:prototype]
assignee: "unassigned"
depends_on: [HMR Architecture, Renderer Contract]
---

## Question

What does `vexr dev` do, and what does its HMR protocol look like? The answer
must define file watching, build scheduling, WebSocket messages, reload states,
error overlay behavior, cache location, and the first commands a developer runs.
