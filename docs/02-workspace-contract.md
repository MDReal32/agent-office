# Workspace contract

This page is what a repository must provide to be an agent office workspace. Everything the office used to assume about the one repository it was built in is listed here, either as a fixed convention or as a setting in `.claude/office/office.yml`. The office's code reads the workspace only through this contract.

## What the workspace holds

| Path                           | Fixed or configured        |
| ------------------------------ | -------------------------- |
| `.claude/office/office.yml`    | Fixed path                 |
| `.claude/agents/*.md`          | `agents`                   |
| The coordinator's person file  | `coordinator.person`       |
| The coordinator's instructions | `coordinator.instructions` |
| The assistant's person file    | `assistant.person`         |
| `.claude/settings.json`        | Claude Code's own          |

`agent-office setup` creates what a new workspace lacks: a starting `office.yml` naming the GitHub organization, HR's agent file, and the plugin's entries in `.claude/settings.json`, whose marketplace is the office's npm package at the office's version, or the office's checkout when it runs from one. The coordinator needs no agent file of its own, and its person and instructions files are optional.

Everything else the agents read, such as `CLAUDE.md`, the rules and the workspace's own hooks, Claude Code loads by itself, because every session runs with the workspace as its working directory.

## Agent files and desks

The office's agents are the agent files in the `agents` folder, and nothing else: Claude Code's own agents, such as Explore, and agents from plugins get a desk in the lobby only when they work. An agent is known by the `name` in its file, or by the file's name when it has none. Its frontmatter's `department` gives it its desk: the agent sits in the room `office.yml` lists that department under, and in the lobby when no room lists it or it names none. The `person` block is who the agent is drawn as. Claude Code ignores both keys.

```yaml
---
name: frontend-programmer
description: Builds the page's features.
department: frontend
person:
  name: Alex
  gender: female
  look: {"skin": "#d8a47f", "hair": "curly", "hairColor": "#2b1b12", "top": "#d97757", "bottom": "#334155", "glasses": false, "beard": false}
---
```

The office reads the agent files and `office.yml` when it starts and again whenever it changes them itself, so a change made from the page shows at once, on every open page.

## `office.yml`

The schema, with example values. The service validates it with zod at start and names the first wrong field. Every path is relative to the workspace's root and may not lead out of it. Only `coordinator.agent` is required; the comments say what the others default to.

```yaml
# Where the agent files live; default .claude/agents
agents: .claude/agents

# The agent people chat with. It sits in the room that holds its department, or in the lobby.
# Its department, model, person and starting instructions are optional.
coordinator:
  agent: coordinator
  department: management
  model: opus
  person: .claude/office/coordinator.md
  instructions: .claude/office/coordinator-instructions.md

# The person drawn for Claude Code sessions outside the office, which sit in the coordinator's room; optional
assistant:
  person: .claude/office/assistant.md

# The office's rooms, each with the departments it holds, in seating order; a room may hold none yet; default none
rooms:
  management: [management, hr]
  engineering: [frontend, backend, qa]
  lab: []

# Who may sign in with GitHub; without it nobody can sign in
sign-in:
  github-org: example-org

# Agents allowed to change the workspace, and how far; every other agent only reads; default none
writers:
  hr-policy:
    paths:
      - .claude/agents
      - docs/templates
    programs: [git, gh]
    commands: [yarn nx run docs:check]
    clean-checkout: true
```

`writers` replaces the writer rules that are hardcoded in the service today (the HR role's writable directories, its allowed programs and its queue). An agent listed there may use the file tools inside its `paths`, run its `programs` with any arguments and its `commands` exactly as written; with `clean-checkout: true`, a request to it waits until no other agent or session is working and the checkout is clean, pushed and on a branch with an upstream. Narrower checks on those programs, such as which git and `gh` subcommands an agent may run, belong to the workspace's own hooks, not to the office.

## The plugin

The office ships its activity hook as a Claude Code plugin, `agent-office`, and this repository doubles as the plugin's marketplace: `.claude-plugin/marketplace.json` at its root lists the plugin, which lives in `plugin/`. Its hook runs on `PreToolUse`, `UserPromptSubmit`, `SubagentStop`, `Stop` and `StopFailure` in every session, in the background, and posts each report to the office service's activity route. It gives up after two seconds when the office isn't running, so sessions never wait on it.

| Path                                | Holds                                                                                  |
| ----------------------------------- | -------------------------------------------------------------------------------------- |
| `.claude-plugin/marketplace.json`   | The marketplace, named `agent-office`, with the plugin at `./plugin`                   |
| `plugin/.claude-plugin/plugin.json` | The plugin's manifest                                                                  |
| `plugin/hooks/hooks.json`           | The five hook entries, each running `node` on the hook through `${CLAUDE_PLUGIN_ROOT}` |
| `plugin/hooks/office-activity/`     | The hook itself                                                                        |

The office's npm package holds the same files, so it is a marketplace too. A workspace enables the plugin in its `.claude/settings.json`, which every session there reads once the folder is trusted; setup writes it, with the package at the office's version, so every machine that clones the workspace fetches the same plugin:

```json
{
  "extraKnownMarketplaces": {
    "agent-office": {
      "source": { "source": "npm", "package": "@agent-office/cli", "version": "1.0.0" }
    }
  },
  "enabledPlugins": {
    "agent-office@agent-office": true
  }
}
```

A marketplace in a git repository works as well, `{ "source": "github", "repo": "example-org/agent-office" }`; a private repository is cloned with the git credentials of the machine the session runs on, over SSH when it works and otherwise HTTPS through git's credential helper, such as the one `gh auth setup-git` sets up. For working on the plugin itself, `claude --plugin-dir <path to this repository>/plugin` loads it for one session without installing it, and `claude plugin validate .` and `claude plugin validate plugin` check the marketplace and the plugin.

| Setting                | Where                                       | Holds                                                                                                                                                                                     |
| ---------------------- | ------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `AGENT_OFFICE_URL`     | The environment, else the office's database | Where the office runs, which the office and the hook both read; default `http://localhost:3500`. The hook reads the address setup saved from `agent-office.db`, with Node's `node:sqlite` |
| `AGENT_OFFICE_SESSION` | Set by the office itself                    | Marks the office's own sessions, so the hook doesn't report them twice                                                                                                                    |

## What stays out of the workspace

The office keeps its chat and session history in its own database, `agent-office.db` at the workspace's root, which the workspace's git ignores; it never commits it. The office's settings, its secrets and its sign-in are its own, in that database; it never reads the workspace's `.env`. The office writes to the workspace in two ways only: the superadmin's changes to the rooms and agents from the page, which change `office.yml`'s `rooms` and the agent files, and an agent the workspace lists under `writers`.
