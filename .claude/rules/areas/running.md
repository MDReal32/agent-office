---
paths:
  - "apps/server/src/{cli,launch,setup,settings,multirepo,connect,update,database}/**/*"
  - "tools/**/*"
---

# Setup, Start and Updates

- `docs/01-architecture.md` has "Running it", "An office home", "Releasing it" and "Settings". `docs/06-own-work.md` has "Its own updates".
- Settings come from setup and live in the database, never in the workspace's `.env`.
- A step that changes a person's files puts everything back when it fails.
- `yarn try:office --port 3700` opens an office in a throwaway folder with a stand-in for Claude Code.
