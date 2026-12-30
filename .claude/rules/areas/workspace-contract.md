---
paths:
  - "apps/server/src/{workspace,floor_plan,roster,company,brief,hiring}/**/*"
  - "apps/server/{agent-templates,starting-agents}/**/*"
  - "plugin/**/*"
  - "**/office.yml"
---

# The Workspace Contract

- `docs/02-workspace-contract.md` is what a workspace can rely on: agent files and desks, `office.yml`, the company brief and the plugin. A change to any of them changes its section too.
- A key that is new in `office.yml` is optional, with a default that keeps today's offices as they are.
- Templates are written with variables such as `{{name}}` and `{{company}}`, never with a name, currency or country.
