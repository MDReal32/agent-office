---
paths:
  - "**/package.json"
  - "**/Cargo.toml"
  - "plugin/**/*"
  - "apps/server/src/{claude,hook,session}/**/*"
---

# Libraries and Claude Code

- Before using a library API, check the installed version's types or docs. Never code against a remembered API. This matters most for the Claude Agent SDK, Claude Code's flags and its plugin format, which change often.
- Check a command's flag with `--help` instead of guessing it.
- Use Node 26.
