---
paths:
  - "{apps,libs,tools,plugin}/**/*"
  - "nx.json"
  - "package.json"
---

# Nx Task Rules

- Run tasks with `yarn nx run <project>:<target>`, or `yarn nx run-many -t build lint test` for all. Biome lints and formats, Vitest tests, Vite builds, and Cargo runs behind the same targets.
- Prefer running build, lint, test, e2e, and similar workspace tasks through Nx rather than directly through the underlying tooling.
- Prefix Nx commands with the workspace package manager instead of relying on a globally installed CLI.
- For workspace navigation, project relationships, targets, and dependencies, use Nx-aware workspace tooling when available.
- Verify unfamiliar Nx CLI flags before using them; do not guess flags.
- For scaffolding, use the appropriate Nx generator workflow rather than manually inventing project structure when a generator is intended.
- Use Nx documentation for advanced configuration, unfamiliar flags, migrations, plugin configuration, and edge cases rather than for routine syntax already known from the workspace.
