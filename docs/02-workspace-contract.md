# Workspace contract

This page is what a repository must provide to be an agent office workspace. Everything the office used to assume about the one repository it was built in is listed here, either as a fixed convention or as a setting in `.claude/office/office.yml`. The office's code reads the workspace only through this contract.

## What the workspace holds

| Path                              | Fixed or configured        |
| --------------------------------- | -------------------------- |
| `.claude/office/office.yml`       | Fixed path                 |
| `.claude/office/company-brief.md` | Fixed path, optional       |
| `.claude/agents/*.md`             | `agents`                   |
| The coordinator's person file     | `coordinator.person`       |
| The coordinator's instructions    | `coordinator.instructions` |
| The assistant's person file       | `assistant.person`         |
| `.claude/settings.json`           | Claude Code's own          |

`agent-office setup` creates what a new workspace lacks: a starting `office.yml` naming the GitHub organization, HR's and the coordinator's agent files, each with a look of their own and a name people have in the company's country, and the plugin's entries in `.claude/settings.json`, whose marketplace lists the plugin's npm package at the office's version, or is the office's checkout when it runs from one. The coordinator needs no agent file of its own, and its person and instructions files are optional.

In an [office home](01-architecture.md#an-office-home) the config is the home's own `office.yml`, whose `multirepo` section names the project. The project is then the workspace: every other path here is relative to it, not to the home. A project's `.claude/office/office.yml` may not have that section. Each project under `work` works in the repository of its name in `repos/`, unless its `directory` says otherwise, and two projects in one repository are refused.

```yaml
multirepo:
  main: repos/shop
```

A home made from an empty folder has no `multirepo` section. Its `office.yml` is about the office alone, because its repositories may belong to different people and organizations:

```yaml
# The office itself. Its owner is a GitHub user and the only one who may enter: whoever signed in during setup.
office:
  name: Example Office
  owner: octocat

# The coordinator who talks with the owner
coordinator:
  agent: coordinator

# The repositories in repos/, by their folder's name, with their address on GitHub
repos:
  shop:
    github: example-org/shop
  blog:
    github: octocat/blog
```

When one of the repositories is the office itself, `office.update` has the office keep itself up to date:

```yaml
office:
  update:
    # The project that is the office
    project: agent-office
    # Run in a clone of its own, with AGENT_OFFICE_COMMIT set to the commit it builds
    build: yarn install --immutable && yarn nx run @agent-office/client:build && cargo build --release -p agent-office
    # What the build makes, inside the clone
    executable: dist/target/release/agent-office
```

The build runs outside the agents' sandbox and becomes the office, so only the home's own file can name it, and it takes only what is on the branch the owner merges to. [The office's own work](06-own-work.md#its-own-updates) says how an update goes.

A `sign-in` section has no place beside `office`; an organization belongs in its repository's own `.claude/office/office.yml`. The office refuses to start when a repository listed here has no folder in `repos/`.

Each repository has an office of its own, described by its own `.claude/office/office.yml` as if it were alone: its `coordinator`, its `agents`, and under `work` its `projects`, `agents`, `model`, `backup-model`, `effort` and `worktrees`. What it doesn't name of the last four is the home's. Without a file, or without `projects` in it, the repository itself is the project, under its name in the home. A project's `directory` has to be inside its repository, and the home's own file names no `work.projects`. Everything else of a home, such as the limits, the owner's chat and the release time, is said once, in the home's file. A repository whose file is wrong is left out, with the reason in the log and told to the coordinator, and the others go on.

A home with two or more repositories has a master coordinator, described by the home's own agent file: it belongs to the office and to no repository, and is the only one who talks with the owner. It passes an instruction to the coordinator of the repository it is for, and can ask that one questions. The repository's coordinator plans the instruction with its own instructions and models, and gives each task to one of the repository's agents that may change files and has no other part in the work, by the agents' descriptions. A task none of them fits goes to `work.agents.builder`, or to the office's own builder. In a home with a single repository one coordinator does both jobs: they talk with the owner and lead the repository, from its folder and with its coordinator's instructions and model, as the person the home's agent file describes, or the repository's when the home describes nobody. At the first start after a second repository is listed they become the master alone, and each repository gets a coordinator of its own. A workspace that is one repository has just its coordinator. Whoever talks with the owner may read the whole home except `.state` and `.env` files. Until a repository describes its coordinator in an agent file of its own, they go by “Coordinator of shop”; the master's name and face are never lent to them.

Each repository brings its own rooms and agents, as its `office.yml` and agent files have them, whether the home has one repository or several. In the office they go by the repository's name and their own, `shop:reviewer`, so two repositories may both have a reviewer; the page shows “Reviewer of shop”. A room is `Shop: Quality` on its sign, and agents without a room share one named `Shop`. An agent file that can't be read, or a second one of the same name, is left out with the reason in the log. An agent is written to from the page like any other: it answers from its own repository, reads only there and changes nothing. When it does a part of the work, it is drawn at the same desk. A repository connected from the chat brings all of this at once. One the owner asks out in the chat, as with `disconnect shop`, takes all of it along once they said yes in the window that opens on the page, and [the architecture](01-architecture.md#an-office-home) has what happens then. Every ten seconds the office looks whether the rooms or agents on disk changed, so nothing of it needs a restart.

The page's chat opens with the coordinator who talks with the owner. Beside them it lists the coordinator of each repository and then the other agents, whether or not anybody wrote to them before. What is written to a repository's coordinator goes to the master as a message about that repository. A Claude Code session outside the office is seen at its desk and not in the chat.

Everything else the agents read, such as `CLAUDE.md`, the rules and the workspace's own hooks, Claude Code loads by itself, because every session runs with the workspace as its working directory.

## Agent files and desks

The office's agents are the agent files in the `agents` folder, and nothing else: Claude Code's own agents, such as Explore, and agents from plugins get a desk in the lobby only when they work. An agent is known by the `name` in its file, or by the file's name when it has none. Its frontmatter's `department` gives it its desk: the agent sits in the room `office.yml` lists that department under, and in the lobby when no room lists it or it names none. The `person` block is who the agent is drawn as. Claude Code ignores both keys, and `backup-model` too.

`model`, `backup-model` and `effort` say what the agent thinks with. It goes on with the backup model when its own is unavailable, when its limit is reached, or when the plan has no credit for it, and tries its own again when its session next starts. An agent the coordinator hands a task gets the task again with its backup model. `effort` is `low`, `medium`, `high`, `xhigh` or `max`; the backup model gets the same.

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

The office reads the agent files and `office.yml` when it starts and again whenever it changes them itself, so a change made from the page shows at once, on every open page. A change made by hand shows at the next start or with the next change from the page.

Two agent files with the same name are refused, naming both, since the name is what an agent is addressed by. When a file can't be read, a change from the page is refused with that file's name and writes nothing; it works again once the file is mended. Saving an agent from the page writes its frontmatter anew, so its quotes may change and its comments are lost; saving it with nothing changed leaves the file alone. `office.yml` is edited in place and keeps both.

A save from the page never undoes a change made meanwhile, by another page or by hand: the page sends what its form opened with, and when the agent or room is no longer that, the office refuses the save, writes nothing and leaves the form open with what was typed. An agent and the room picked for its department are saved together, so a refused agent leaves no new room behind, and an edit that moves no agent leaves the rooms alone.

The page saves an agent only with a description of at most 5,000 characters, instructions of at most 50,000 and at most 100 tools, each named in at most 200, and a room with at most 100 departments. A comma separates tools except inside brackets, so `Bash(git add:*, git commit:*)` is one tool.

The coordinator's agent file is the one `coordinator.agent` names. The office takes its instructions, model, backup model, effort, department and person from there, unless `office.yml` gives them. It reads the instructions, model, backup model and effort when it starts, so a change to those shows after a restart.

## `office.yml`

The schema, with example values. The service checks it at start and names what is wrong. Every path is relative to the workspace's root and may not lead out of it. Only `coordinator.agent` is required; the comments say what the others default to.

```yaml
# Where the agent files live; default .claude/agents
agents: .claude/agents

# The agent people chat with. It sits in the room that holds its department, or in the lobby.
# Everything but its name is optional. It goes on with the backup model when its own is unavailable or
# its limit is reached; effort is low, medium, high, xhigh or max.
coordinator:
  agent: coordinator
  department: management
  model: fable
  backup-model: opus
  effort: xhigh
  person: .claude/office/coordinator.md
  instructions: .claude/office/coordinator-instructions.md

# The person drawn for Claude Code sessions outside the office, which sit in the coordinator's room; optional
assistant:
  person: .claude/office/assistant.md

# What the agents the office ships know of the company; optional. Without a country the office takes the
# one its computer's time zone belongs to, and the rest follows from the country. The name defaults to
# the GitHub organization, and the market, where the customers are, to the country.
company:
  name: Example
  country: DE
  market: Germany and Austria
  language: German
  currency: Euro (EUR)
  time-zone: Europe/Berlin
  weekend: Saturday and Sunday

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

# The projects the office works on by itself, see "The office's own work" below; default none
work:
  projects:
    shop:
      directory: .
```

An agent listed under `writers` may use the file tools inside its `paths`, run its `programs` with any arguments and its `commands` exactly as written; with `clean-checkout: true`, a request to it waits until no other agent or session is working and the checkout is clean, pushed and on a branch with an upstream. Listing a program trusts the agent with everything that program can do, and `git` or a shell can run any other, so list only what the agent needs. Narrower checks on those programs, such as which git and `gh` subcommands an agent may run, belong to the workspace's own hooks, not to the office.

## The company brief

`.claude/office/company-brief.md` says what everyone working for the company must know: what it does, its customers, how it earns money, its market, its rules, its brand, how it builds, where it stands, its risks and what comes next. Every repository of a home has its own, since each is a product with customers of its own, and a project is planned only with its repository's. Every statement names its source and says whether it is a fact, a founder's word or a guess. Commit it, so the whole team and every session have it. The office leaves that to the owner and never commits a brief itself. A brief tells plans and risks, so read it before you commit it to a public repository. Each of the office's sessions is told to read it before work that depends on it.

The superadmin has it written from the page, which takes three Claude sessions and reads the whole repository, or writes it by hand; the office takes any Markdown file. What only a founder can answer stands above the text, with what the office goes by until then:

```markdown
---
questions:
- question: Who pays, the shop or its guest?
  why: It decides where the prices are shown.
  guess: The shop.
  answer: null
changes: null
---

# What we do
```

An answer can be typed on the page or into the file, and the next study writes the brief with it and asks no more. A study keeps what a person added or changed, and when the file changes while it runs, it writes nothing and says so.

In a home each repository's `company` section says whose brief it is. What it leaves out is the home's, unless it names a country of its own, and its name defaults to the repository's. A study writes what the office only assumed from its computer's time zone as a guess.

With several repositories the page has a picker for the one it shows, and the superadmin can have all of them studied, or those without a brief. Studies run one after another. One asked for by itself starts even when the plan's usage lets no new work start; many at once wait for that, and a failed one doesn't stop the next. A restart goes on with those that weren't finished, and a brief can be changed by hand while its study waits.

A study's sessions don't open files that commonly hold secrets: `.env` files, `*.pem`, `*.key`, the office's database and `.git`. A secret kept anywhere else in the workspace can be read by it, as by any agent.

## The plugin

The office ships its activity hook as a Claude Code plugin, `agent-office`. It reports every session in the workspace to the open office: its prompts, tools and subagents, and when a turn or the session ends.

| Event                              | What the office does with it                                            |
| ---------------------------------- | ----------------------------------------------------------------------- |
| `UserPromptSubmit`                 | Seats the session, shows the prompt and starts its work                 |
| `PreToolUse`                       | Shows the tool, a subagent's start, and what the agent said before it   |
| `SubagentStop`                     | Ends the subagent's work                                                |
| `Stop`, `StopFailure`, `Interrupt` | Ends the turn                                                           |
| `SessionEnd`                       | Ends the session's work and clears its desk; its words stay in the chat |

`Interrupt` needs Claude Code 2.1.335. A session that ends without saying so, such as one that was killed, counts as working until it has been silent for 15 minutes; until then a writer with `clean-checkout` waits for it.

The hook costs a session next to nothing. It is a few lines of shell that look for `.claude/office/run/hook` in the workspace, or in the main checkout when the session runs in a worktree, and stop there when no office is open. The file holds only the open office's name, and the file of that name in `~/.agent-office/offices` says where the office is and which executable to run, so a repository that brings a run folder of its own never chooses the program. With an office open they run its own executable, `agent-office hook`, which posts the event and gives up after two seconds, in the background for every event but `Interrupt` and `SessionEnd`.

The office takes a report only with the key it wrote into that file in the home folder, which it draws anew at each start and only the person who runs it can read. So another person's program or a web page can't report anything, while a program that person runs can still read the key, as it can read their Claude Code transcripts. A report therefore never speaks for anyone but its own session: what a subagent does shows at its desk, but nothing is put in the chat in its name, and an agent whose name starts with `founder-` or `session-`, the office's own desks, is refused. Sessions and agents the workspace doesn't describe share 50 desks, and one more takes the desk that has shown no work the longest.

| Path                                | Holds                                                                           |
| ----------------------------------- | ------------------------------------------------------------------------------- |
| `.claude-plugin/marketplace.json`   | This repository as a marketplace, with the plugin at `./plugin`                 |
| `plugin/.claude-plugin/plugin.json` | The plugin's manifest                                                           |
| `plugin/hooks/hooks.json`           | The seven hook entries, each running the script through `${CLAUDE_PLUGIN_ROOT}` |
| `plugin/hooks/report-activity.sh`   | The script                                                                      |

A workspace enables the plugin in its `.claude/settings.json`. Setup writes it, with the plugin at the office's version, and moves it to the new version when a newer office's setup runs:

```json
{
  "extraKnownMarketplaces": {
    "agent-office": {
      "source": {
        "source": "settings",
        "name": "agent-office",
        "plugins": [
          {
            "name": "agent-office",
            "source": { "source": "npm", "package": "@agent-office/plugin", "version": "0.1.0" }
          }
        ]
      }
    }
  },
  "enabledPlugins": {
    "agent-office@agent-office": true
  }
}
```

Claude Code reads this once the folder is trusted, but each person still installs the plugin once in the workspace:

```bash
claude plugin install agent-office@agent-office --scope project
```

Claude Code also has a marketplace source of the type `npm`, which fails to load in 2.1.353, so the marketplace is written out in the settings instead. A checkout works as `{ "source": "directory", "path": "<path to this repository>" }`, on the machine that has it. For working on the plugin itself, `claude --plugin-dir <path to this repository>/plugin` loads it for one session without installing it, and `claude plugin validate .` and `claude plugin validate plugin` check the marketplace and the plugin.

The office marks its own sessions with `AGENT_OFFICE_SESSION`, so the hook doesn't report them twice.

## The office's own work

With a project under `work`, the office plans, builds, reviews, tests and releases features by itself, as [its own page](06-own-work.md) describes. A project needs nothing but its name; everything else has a default:

```yaml
work:
  # From how many percent of the plan's fuller window the office works with fewer agents, starts nothing at all, and pauses.
  # It takes no new jobs from 5 % before it starts nothing at all.
  # The superadmin can choose another stop for each window on the settings page, for a while or for good
  usage:
    few-agents-from: 70
    no-new-tasks-from: 80
    pause-from: 85
  parallel-agents: 4
  few-agents: 2
  # How long an agent told to save has before the office stops it
  save-minutes: 3
  # How long one run of an agent may be before it hands over to a new one
  run-minutes: 30
  # Whether each task gets a folder of its own to work in: `on`, `off`, or `auto`, where only a task that
  # starts while another works in the project's folder does. A project can say otherwise
  worktrees: auto
  # When the owner hears of the day's release, in the company's time zone
  release-time: "18:00"

  owner-chat:
    # How long the owner must be quiet before everything they wrote is answered at once
    wait-for-more-seconds: 10
    # How often what isn't urgent goes out at most
    news-every-minutes: 60
    # When the owner isn't disturbed, unless production is down
    quiet-hours:
      from: "00:00"
      to: "09:00"
    # How long an agent's question waits for the others before the coordinator speaks up,
    # and how much longer before the owner is asked
    coordinator-answers-after-minutes: 2
    owner-asked-after-minutes: 60

  # The workspace's agents that do each part; without one the office's own instructions alone do.
  # The builder can't also be the reviewer or the tester.
  agents:
    planner: coordinator
    builder: developer
    reviewer: architect
    tester: qa
  # For parts whose agent file names none
  model: fable
  backup-model: opus
  effort: xhigh

  projects:
    # Letters, digits, - and _
    shop:
      # The project's checkout, relative to the workspace's root. The office reads only where it was cloned from.
      # Default the workspace itself, and in an office home the repository whose file this is
      directory: .
      # What else the owner calls it
      also-called: [the shop, web shop]
      # The branch only the owner merges to; default the remote's default branch
      base-branch: main
      integration-branch: agent-office/integration
      # Default what `work` says
      worktrees: on
      brain: .claude/office/project-brain.md
      # The tester's end-to-end tests, which no builder can change
      qa-tests: [e2e]
      # The folder of the short pages on the parts of the code, relative to the project's root, which plan,
      # build, fix and review briefs list with their warnings; default docs/code. See "Pages of the code" in
      # docs/06-own-work.md
      code-pages: docs/code
      # Hosts the agents' commands may reach; default none but this machine
      domains: [registry.npmjs.org]
      # Variables every agent's commands get, such as addresses a build asks for; default none. Never a
      # secret: this file is in git, and agents can read them
      environment:
        API_URL: http://localhost:{port+1}
      # How to start the app on this machine, in words or commands, and where it opens; default none.
      # `{port}` and `{port+1}` to `{port+9}` are ports that only the agent at work has, here and in
      # `environment`. `PORT` is `{port}` unless `environment` or the front of `start` sets it
      app:
        start: yarn install && yarn dev --port {port}
        url: http://localhost:{port}
      # The MCP server the tester works a browser with; default Playwright's,
      # in Google Chrome or, where that isn't installed, in Microsoft Edge
      browser:
        command: npx
        args: ["-y", "@playwright/mcp@0.0.88"]
      # Where alpha runs; default none. The office pushes the tested commit to `branch` and the project's
      # own CI deploys it. With `version-url`, a page that shows the commit alpha runs, it knows when
      # that is done, and otherwise it waits `wait-minutes`
      alpha:
        branch: alpha
        url: https://alpha.example.org
        version-url: https://alpha.example.org/version
        wait-minutes: 20
      # Releases a project without alpha on the local test alone, and the release says so
      release-without-alpha: false
      # How the tester gets alpha's mobile app; default none
      mobile:
        start: Install the newest build from the test track on the booted simulator
      # The running product, which the owner hears about when it's down; default none
      production:
        url: https://example.org
        down-after-minutes: 3
      # Where tasks are written down for people: `github`, or a ClickUp list; default none
      tasks:
        platform: clickup
        list: "901234567"
        token-variable: CLICKUP_TOKEN
        done-status: complete
```

A project without `alpha` is never released unless `release-without-alpha` says it may be. The task platform's token is the one secret the office reads by name: from its own environment, or from the `.env` at the workspace's root while git ignores that file.

In the project's repository the office pushes only branches that start with `agent-office/`, the integration branch and `alpha.branch`, and never the base branch. Protect the base branch on GitHub too, so that holds for everyone.

## What stays out of the workspace

The office keeps its chat and session history in its own database, `agent-office.db` at the workspace's root, which the workspace's git ignores; it never commits it. What a running office keeps in `.claude/office/run` is ignored too. The office's settings, its secrets and its sign-in are its own, in that database; it reads nothing from the workspace's `.env` but the task platform's token a project names. The office writes to the workspace's checkout in three ways only: the superadmin's changes to the rooms and agents from the page, which change `office.yml`'s `rooms` and the agent files; the company brief, when the superadmin has the company studied, answers a question or edits the text; and an agent the workspace lists under `writers`. Its own work never touches the checkout: it happens in clones in the person's home and reaches the repository as pushed branches and pull requests.
