# Agent office

The agent office is a web page where people watch Claude Code agents at work in a repository and talk to them. It draws the repository's departments as rooms and their roles as desks in a 3D office, runs a coordinator agent the people chat with, lights up each desk while its agent works, and shows every Claude Code session opened in that repository as it happens. It can also [work by itself](docs/06-own-work.md): the owner writes one line, in the office or on Discord, and gets a release pull request that was built, reviewed and tested by agents.

It is a standalone project. It knows nothing about any one repository: it is started next to a checkout, the **workspace**, and reads how that workspace is organized from a config file the workspace keeps, `.claude/office/office.yml`.

> **Status:** the office runs, as one native executable written in Rust. Its npm packages are built and tested here but not published yet, and the desktop app is still to come, as [the migration plan](docs/03-migration-plan.md) says.

## Using it

In the repository the agents work in:

```bash
npm create agent-office      # once: installs the office there and asks for its settings
npx agent-office start       # opens the office in the background and in the browser
npx agent-office stop
```

Setup adds scripts for them, so `yarn agent-office` or `npm run agent-office` starts it too. Signing in needs a GitHub App and a GitHub organization, which setup asks for. Each person who wants their own Claude Code sessions to show up in the office installs its plugin once in the workspace:

```bash
claude plugin install agent-office@agent-office --scope project
```

The office can also keep its files out of the repository, in a folder around it. `--multirepo` starts such a folder, makes one in an empty folder, and offers to move a repository into one; when anything goes wrong on the way, it puts everything back:

```bash
npx agent-office --multirepo
```

[The architecture page](docs/01-architecture.md#an-office-home) says what it does step by step.

Until the packages are on npm, [the architecture page](docs/01-architecture.md#from-a-checkout) says how to run the office from a checkout.

## How it runs

```text
┌────────────────────────────┐        ┌──────────────────────────────────────────┐
│ agent-office               │        │ workspace (any repository)               │
│                            │        │                                          │
│  page and API  :3500       │        │                                          │
│       │                    │        │                                          │
│       ├────────────────────┼─ cwd ──▶ Claude Code runs here, loading its       │
│       │                    │        │ .claude/agents, CLAUDE.md, rules, hooks  │
│       │ activity           │        │                                          │
│       ◀────────────────────┼────────┤ agent-office plugin hook (every session) │
│                            │        │ .claude/office/office.yml (the contract) │
└────────────────────────────┘        └──────────────────────────────────────────┘
```

The office runs inside its workspace: `agent-office`, run in the workspace, finds the nearest `.claude/office/office.yml` from there, reads it, and starts every agent session with the workspace as its working directory, so Claude Code loads the workspace's own agents, instructions, rules and hooks. The workspace enables the office's Claude Code plugin, whose hook reports every session's prompts, tools and subagents back to the office. The office is one process on port 3500 that serves the page and its API, about 10 MB of memory while nobody talks to an agent; a Claude Code process runs beside it only while an agent works and for two minutes after.

## Working on it

```bash
yarn install
yarn nx run-many -t typecheck lint test build
yarn pack:office             # builds the npm packages into dist/npm
yarn release                 # packs them and publishes them to npm
```

The server is a Rust crate in `apps/server` and the page a React app in `apps/client`; it needs Node 26 and Rust. In development the page has its own Vite dev server on port 3000. `yarn try:office --port 3700` opens an office in a throwaway folder, with a stand-in for Claude Code, and prints how to sign in: it needs no account and touches none of your own offices.

## Watching the office in a browser

Claude Code can open the office page in Firefox through the Playwright MCP server that [`.mcp.json`](.mcp.json) registers for this repository, so you watch the window it drives. Set it up once on each machine:

```bash
yarn setup:browser
```

It installs the Firefox build that server drives, writes the server's config with the profile's absolute path to `~/.playwright-mcp/firefox.json`, and creates the profile in `~/.playwright-mcp/firefox-profile`, in the home folder so every clone shares it, with Bitwarden and vertical tabs whose sidebar holds Bitwarden. It writes those settings only into a new profile, so whatever you change in that Firefox afterwards is kept. Then start Claude Code here and allow the `playwright` server when it asks.

## Where to read next

| Document                                            | What it holds                                                                                           |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| [Architecture](docs/01-architecture.md)             | The packages, the runtime, the data flow and the environment variables                                  |
| [Workspace contract](docs/02-workspace-contract.md) | What a workspace must provide: `office.yml`, the layout, the plugin                                     |
| [Migration plan](docs/03-migration-plan.md)         | How the code moved here with its history, and the steps still to come                                   |
| [Decisions](docs/04-decisions.md)                   | What was decided and when, why, and what lost; the open questions                                       |
| [The office's own work](docs/06-own-work.md)        | How it plans, builds, reviews, tests and releases by itself, and how it talks with the owner on Discord |
| [What is blocked](docs/blocked.md)                  | What waits for the owner, and what couldn't be checked                                                  |
| [Product](docs/05-product.md)                       | What the office is becoming: roles, agents, work, approvals and more                                    |
| [Working together](docs/07-working-together.md)     | How the office, its agents and other sessions know of each other and pass tasks on, with the open work  |
| [Roadmap](docs/08-roadmap.md)                       | What the owner wants built next, step by step                                                           |
