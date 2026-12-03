# Agent office

The agent office is a web page where people watch Claude Code agents at work in a repository and talk to them. It draws the repository's departments as rooms and their roles as desks in a 3D office, runs a coordinator agent the people chat with, lights up each desk while its agent works, and shows every Claude Code session opened in that repository as it happens.

It is a standalone project. It knows nothing about any one repository: it is started next to a checkout, the **workspace**, and reads how that workspace is organized from a config file the workspace keeps, `.claude/office/office.yml`.

> **Status:** this repository holds the plan only. The code still lives in the monorepo it was first built in, and moves here as [the migration plan](docs/03-migration-plan.md) describes. Start there.

## How it runs

```text
┌────────────────────────────┐        ┌──────────────────────────────────────────┐
│ agent-office (this repo)   │        │ workspace (any repository)               │
│                            │        │                                          │
│  office page   :3000 ──────┼─ HTTP ─┤                                          │
│  office service :3500 ─────┼─ cwd ──▶ Agent SDK sessions run here, loading its │
│        ▲                   │        │ .claude/agents, CLAUDE.md, rules, hooks  │
│        │ activity          │        │                                          │
│        └───────────────────┼────────┤ agent-office plugin hook (every session) │
│                            │        │ .claude/office/office.yml (the contract) │
└────────────────────────────┘        └──────────────────────────────────────────┘
```

The office runs inside its workspace: `agent-office`, run in the workspace, finds the nearest `.claude/office/office.yml` from there, reads it, and starts every agent session with the workspace as its working directory, so Claude Code loads the workspace's own agents, instructions, rules and hooks. The workspace enables the office's Claude Code plugin, whose hook reports every session's prompts, tools and subagents back to the office service. The page talks only to the service. In development the page has its own Vite dev server on port 3000; built, the service serves the page itself, so the office runs as one process on port 3500.

## Watching the office in a browser

Claude Code can open the office page in Firefox through the Playwright MCP server that [`.mcp.json`](.mcp.json) registers for this repository, so you watch the window it drives. Set it up once on each machine:

```bash
yarn setup:browser
```

It installs the Firefox build that server drives, writes the server's config with the profile's absolute path to `~/.playwright-mcp/firefox.json`, and creates the profile in `~/.playwright-mcp/firefox-profile`, in the home folder so every clone shares it, with Bitwarden and vertical tabs whose sidebar holds Bitwarden. It writes those settings only into a new profile, so whatever you change in that Firefox afterwards is kept. Then start Claude Code here and allow the `playwright` server when it asks.

## Where to read next

| Document                                            | What it holds                                                          |
| --------------------------------------------------- | ---------------------------------------------------------------------- |
| [Architecture](docs/01-architecture.md)             | The packages, the runtime, the data flow and the environment variables |
| [Workspace contract](docs/02-workspace-contract.md) | What a workspace must provide: `office.yml`, the layout, the plugin    |
| [Migration plan](docs/03-migration-plan.md)         | How the code moves here with its history, step by step                 |
| [Decisions](docs/04-decisions.md)                   | What was decided on 2026-12-03, why, and what lost; the open questions |
| [Product](docs/05-product.md)                       | What the office is becoming: roles, agents, work, approvals and more   |
