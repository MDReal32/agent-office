# Architecture

This page describes the agent office as it will stand in this repository once [the migration](03-migration-plan.md) is done: its packages, how it runs against a workspace, and what it is configured with. The behaviour itself is unchanged from the office as it runs today; what changes is where it lives and that nothing about one workspace is written into its code.

## Packages

The repository is an Nx workspace on Yarn: `yarn nx run <project>:<target>`, Biome for linting and formatting, Vitest for tests, Vite for builds.

| Path           | Package                 | Moved from                      | What it is                                                                         |
| -------------- | ----------------------- | ------------------------------- | ---------------------------------------------------------------------------------- |
| `apps/service` | `@agent-office/service` | `apps/server/office`            | The NestJS service: runs the agent sessions and serves the office's API            |
| `apps/page`    | `@agent-office/page`    | `apps/client/office`            | The React page with the three.js office, the chat and the desk panels              |
| `libs/api`     | `@agent-office/api`     | `libs/office-api`               | The HTTP contract both share: auth, events, floor plan, limits, messages, activity |
| `plugin/`      | `agent-office` plugin   | `.claude/hooks/office-activity` | The Claude Code plugin a workspace enables; its hook reports sessions              |

`apps/service/starting-agents` holds the agents the office starts a workspace with, HR for now, which setup writes into the workspace's agents folder. `libs/api` is internal to this repository and is never published. The service's one dependency on another library of the source monorepo, its HTTP headers setup (Helmet and CORS, about twenty lines), is copied into the service, and the source monorepo's shared Vite helper is replaced by the office's own Vite configs.

## The service

The service keeps the module layout it has today:

| Module                     | Does                                                                                                                                                      |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `workspace`                | Finds the workspace it runs inside, the nearest folder holding `.claude/office/office.yml`, and loads its `office.yml`                                    |
| `floor-plan`               | Builds the rooms and desks from `office.yml`'s rooms and the agent files' departments, and again whenever the office changes them                         |
| `session`                  | Runs the coordinator and directly addressed agents through the Claude Agent SDK, with the workspace as `cwd`; the tool-approval gate and the writer queue |
| `checkout`                 | Reads the workspace's git state for the writer queue's clean-checkout condition                                                                           |
| `activity`                 | Receives the plugin hook's reports and turns them into office events                                                                                      |
| `events`                   | The event stream the page subscribes to                                                                                                                   |
| `office`                   | Chat messages, founder desks, images                                                                                                                      |
| `roster`                   | The superadmin's editing of the rooms in `office.yml` and the agent files from the page, Claude's drafts of new agents, and the office's own agent tools  |
| `auth`, `github`, `access` | GitHub sign-in limited to one organization, the superadmin (the first person to sign in), loopback-only listening                                         |
| `database`                 | The office's SQLite database, `agent-office.db` in the office's root: its schema migrations, and a one-time import of the old `data` folder               |
| `history`                  | Keeps the chat, its images and the saved session ids between restarts, in the database                                                                    |
| `limits`                   | The subscription's usage limits                                                                                                                           |
| `hiring`                   | Opens the pull request that adds a new agent, with HR's words, and seats the agent as being hired until its file is in the workspace                      |

Agent sessions sign in to Claude with a person's subscription, not an API key, so their use counts against that subscription: with the token in `CLAUDE_CODE_OAUTH_TOKEN` when it is set, and otherwise with the Claude Code login of the machine the office runs on.

## Running it

The office runs inside its workspace, the way git runs inside a repository: `agent-office`, the command the service package provides, is started in the workspace and finds the nearest `.claude/office/office.yml` from the folder it is started in. No setting names the workspace. A workspace installs the office's packages and runs the command:

```bash
yarn install                # in this repository, then
yarn nx run-many -t build
cd <the workspace>
yarn agent-office           # serves the page and the API on http://localhost:3500
```

The command loads the `.env` of the workspace it runs in, and a variable already set in the environment wins over the file. The office runs at one address, `AGENT_OFFICE_URL`, `http://localhost:3500` unless whoever runs it chooses another: it listens there, serves the page's build, `apps/page/build`, there next to the API under its prefix, and answers any other page route with the page's `index.html`. GitHub sends people back there after sign-in, so the GitHub App lists `<AGENT_OFFICE_URL>/ooauth2/callback/github`. The page's files need no sign-in, since the page signs in through the API, but like the API they answer only a loopback host.

In development the page's dev server runs here with `yarn nx run @agent-office/page:start:dev`, on port 3000, and proxies the API to the office at `AGENT_OFFICE_URL`. The page calls the API by relative paths, so it works the same both ways.

The workspace needs `.claude/office/office.yml` and the office plugin enabled, as [the workspace contract](02-workspace-contract.md) describes. The service refuses to start outside a workspace, or when its `office.yml` is invalid, naming what is wrong.

## Environment

The office reads its settings from the `.env` of the workspace it runs in, and the environment overrides them. `.env.example` lists them.

| Variable                   | Holds                                                                                                                   |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `AGENT_OFFICE_URL`         | Where the office runs, serves the page and gets people back from GitHub; default `http://localhost:3500`, loopback only |
| `GITHUB_APP_CLIENT_ID`     | The GitHub App for signing in; unset, nobody can sign in                                                                |
| `GITHUB_APP_CLIENT_SECRET` | Its secret                                                                                                              |
| `CLAUDE_CODE_OAUTH_TOKEN`  | The subscription token from `claude setup-token`; unset uses the machine's login                                        |

Which GitHub organization may enter is the workspace's to say, in `office.yml`, since it owns the repository.

## Where it is going

The office is becoming an app people install: its data moves into one SQLite database, `agent-office.db`; `agent-office setup` asks once for the workspace and the GitHub App; `agent-office` starts it and opens the browser, `agent-office --desktop` a Tauri window. The command carries its own Node. The steps are at the end of [the migration plan](03-migration-plan.md#after-the-move-an-app-people-install).

## Where it goes later

Today the office runs on a founder's machine against their checkout. The plan is to run it behind the team's VPN on a server with a checkout of its own, which this design already allows: the workspace is just a path, so on a server it is a mounted checkout. Each agent is planned to write to GitHub through a GitHub App of its own, committing through GitHub's API so commits are signed under the agent's name; the office will hold those Apps' credentials, never a person's token or signing key.
