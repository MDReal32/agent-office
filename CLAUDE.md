# Agent office

This repository is the agent office: a Rust service in `apps/server` and a React and three.js page in `apps/client` that run Claude Code agents in a separate repository, the **workspace**, and draw them working in a 3D office. `libs/api` holds the types both share, and `plugin` is the Claude Code plugin a workspace installs.

All rules are in `.claude/rules`, one topic in each file, and nothing is written here twice. Those without `paths` at their top hold for every task. The others hold for the files their `paths` name, and load with them: `code-style` for how code is written, `areas` for what is special about a part and which section of the docs explains it.
