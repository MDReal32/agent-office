---
paths:
  - "apps/server/src/{app,claude,session,events,hook,activity,history,limits,office,mcp,messages,desk}/**/*"
---

# The Service

- `docs/01-architecture.md` says how the parts fit together: "The service" and "Claude Code".
- Nothing runs without work: a Claude Code process ends after two idle minutes, and the office itself stays small in memory.
- A change people should see reaches every open page through an `OfficeEvent`, without a reload or a restart. Its type in `libs/api` changes with it.
