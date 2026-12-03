# Workspace contract

This page is what a repository must provide to be an agent office workspace. Everything the office used to assume about the one repository it was built in is listed here, either as a fixed convention or as a setting in `.claude/office/office.yml`. The office's code reads the workspace only through this contract.

## What the workspace holds

| Path                                 | Fixed or configured        | What the office reads                                              |
| ------------------------------------ | -------------------------- | ------------------------------------------------------------------ |
| `.claude/office/office.yml`          | Fixed path                 | The settings below                                                 |
| `.claude/agents/*.md`                | `agents`                   | Each agent's name and its `person` block (name, gender, look)      |
| `<departments>/<dept>/roles/<role>/` | `departments`              | Which departments and roles exist, so each agent file finds a desk |
| The coordinator's person file        | `coordinator.person`       | The coordinator's `person` block                                   |
| The coordinator's instructions       | `coordinator.instructions` | Text the coordinator session starts with, after the office's own   |
| The assistant's person file          | `assistant.person`         | The person drawn for every Claude Code session outside the office  |
| `.claude/settings.json`              | Claude Code's own          | Enables the office plugin, so every session reports to the office  |

Everything else the agents read, such as `CLAUDE.md`, the rules and the workspace's own hooks, Claude Code loads by itself, because every session runs with the workspace as its working directory.

## Agent files and desks

An agent named `<department>-<role>` sits at the desk of `<departments>/<department>/roles/<role>/`. A role made for one target is named `<department>-<role>--<target>` and gets a desk of its own beside the base role, labelled `Role (target)`. An agent that matches no department, such as Claude Code's own Explore agent, sits in the lobby. The office keeps this naming fixed rather than configurable.

The `person` block is YAML frontmatter:

```yaml
---
person:
  name: Alex
  gender: female
  look: {"skin": "#d8a47f", "hair": "curly", "hairColor": "#2b1b12", "top": "#d97757", "bottom": "#334155", "glasses": false, "beard": false}
---
```

## `office.yml`

The schema, with example values. The service validates it with zod at start and names the first wrong field. Every path is relative to the workspace's root and may not lead out of it. Only `departments` and `coordinator.agent` are required; the comments say what the others default to.

```yaml
# Where the departments live: <departments>/<dept>/roles/<role>/
departments: docs/departments

# Where the agent files live; default .claude/agents
agents: .claude/agents

# The agent people chat with. It sits at its role's desk, or in the lobby when no role folder matches.
# Its model, its person and its starting instructions are optional.
coordinator:
  agent: pm-coordinator
  model: opus
  person: docs/departments/pm/roles/coordinator/README.md
  instructions: .claude/office/coordinator.md

# The person drawn for Claude Code sessions outside the office, which sit in the coordinator's room; optional
assistant:
  person: .claude/office/assistant.md

# Departments that share a room, in seating order; any other department gets a room of its own; default none
rooms:
  management: [pm, po, ba, hr]
  engineering: [programming, qa, cyber-security, docs]
  systems: [architect, devops]

# Who may sign in with GitHub; without it only the root account can sign in
sign-in:
  github-org: example-org

# Agents allowed to change the workspace, and how far; every other agent only reads; default none
writers:
  hr-policy:
    paths:
      - docs/departments
      - .claude/agents
      - docs/templates
    programs: [git, gh]
    commands: [yarn nx run docs:check]
    clean-checkout: true
```

`writers` replaces the writer rules that are hardcoded in the service today (the HR role's writable directories, its allowed programs and its queue). An agent listed there may use the file tools inside its `paths`, run its `programs` with any arguments and its `commands` exactly as written; with `clean-checkout: true`, a request to it waits until no other agent or session is working and the checkout is clean, pushed and on a branch with an upstream. Narrower checks on those programs, such as which git and `gh` subcommands an agent may run, belong to the workspace's own hooks, not to the office.

## The plugin

The office ships its activity hook as a Claude Code plugin, and this repository doubles as the plugin's marketplace. A workspace enables it in its `.claude/settings.json`; the hook then runs on `PreToolUse`, `UserPromptSubmit`, `SubagentStop`, `Stop` and `StopFailure` in every session there, asynchronously, and posts each report to the office service's activity route. It gives up after two seconds when the office isn't running, so sessions never wait on it.

| Setting                | Where                          | Holds                                                                  |
| ---------------------- | ------------------------------ | ---------------------------------------------------------------------- |
| `AGENT_OFFICE_API_URL` | The workspace's settings `env` | The office service's address; default `http://localhost:3500`          |
| `AGENT_OFFICE_SESSION` | Set by the office itself       | Marks the office's own sessions, so the hook doesn't report them twice |

The exact plugin and marketplace file layout (`.claude-plugin/plugin.json`, the hooks file, `.claude-plugin/marketplace.json`, `extraKnownMarketplaces` and `enabledPlugins` in the workspace's settings) is to be checked against Claude Code's plugin documentation for the installed version before it is written, along with how a private GitHub repository is added as a marketplace.

## What stays out of the workspace

The office keeps its chat and session history in `OFFICE_DATA_DIR`, never in the workspace. The office's `.env`, its secrets and its sign-in are its own. The office never writes to the workspace except through an agent the workspace lists under `writers`.
