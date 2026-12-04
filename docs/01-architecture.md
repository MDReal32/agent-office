# Architecture

This page describes the agent office as it will stand in this repository once [the migration](03-migration-plan.md) is done: its packages, how it runs against a workspace, and what it is configured with. The behaviour itself is unchanged from the office as it runs today; what changes is where it lives and that nothing about one workspace is written into its code.

## Packages

The repository is an Nx workspace on Yarn: `yarn nx run <project>:<target>`, Biome for linting and formatting, Vitest for tests, Vite for builds. The server is a Rust crate in a root Cargo workspace, which Nx runs through `@monodon/rust`: Cargo builds and tests it, Clippy lints it and rustfmt formats it.

| Path           | Package                 | Moved from                      | What it is                                                                         |
| -------------- | ----------------------- | ------------------------------- | ---------------------------------------------------------------------------------- |
| `apps/server`  | `agent-office` crate    | `apps/server/office`            | The Rust service on axum: runs the agent sessions and serves the API and the page  |
| `apps/client`  | `@agent-office/client`  | `apps/client/office`            | The React page with the three.js office, the chat and the desk panels              |
| `libs/api`     | `@agent-office/api`     | `libs/office-api`               | The HTTP contract both share: auth, events, floor plan, limits, messages, activity |
| `plugin/`      | `agent-office` plugin   | `.claude/hooks/office-activity` | The Claude Code plugin a workspace enables; its hook reports sessions              |

`apps/server/starting-agents` holds the agents the office starts a workspace with, HR for now, which setup writes into the workspace's agents folder. `libs/api` is internal to this repository and is never published. The service's one dependency on another library of the source monorepo, its HTTP headers setup (Helmet and CORS, about twenty lines), lives in the service's own `http_headers` module, and the source monorepo's shared Vite helper is replaced by the office's own Vite configs.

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
| `database`                 | The office's SQLite database, `agent-office.db` at the workspace's root: its schema migrations, and a one-time import of the old `data` folder            |
| `settings`                 | The settings `agent-office setup` saved in the database, read at start, with an `AGENT_OFFICE_` environment variable overriding each                      |
| `launch`                   | `agent-office` itself: refuses to start before setup has finished, starts the service and opens the office in the browser                                 |
| `setup`                    | `agent-office setup`, the terminal questions that save those settings, create a missing `office.yml`, enable the plugin and write the starting agents     |
| `history`                  | Keeps the chat, its images and the saved session ids between restarts, in the database                                                                    |
| `limits`                   | The subscription's usage limits                                                                                                                           |
| `hiring`                   | Opens the pull request that adds a new agent, with HR's words, and seats the agent as being hired until its file is in the workspace                      |

Agent sessions sign in to Claude with a person's subscription, not an API key, so their use counts against that subscription: with the token setup saved, when it chose one, and otherwise with the Claude Code login of the machine the office runs on. The office drops a `CLAUDE_CODE_OAUTH_TOKEN` left in its environment, so the agents never sign in with one setup didn't choose.

## Running it

The office runs inside its workspace, the way git runs inside a repository: `agent-office`, the command the server package provides, is started in the workspace and finds the nearest `.claude/office/office.yml` from the folder it is started in. No setting names the workspace. Build this repository and link the command onto the PATH once, then run it in the workspace:

```bash
yarn install                # in this repository, then
yarn nx run-many -t build
yarn link:command           # once: puts agent-office on the PATH; yarn unlink:command removes it
cd <the workspace>
agent-office setup          # once, and again to change a setting
agent-office                # serves the page and the API on http://localhost:3500 and opens it in the browser
```

`agent-office` starts only once setup has finished in the workspace, with a GitHub App saved or given by `AGENT_OFFICE_` variables and the GitHub organization in `office.yml`; otherwise, and outside a workspace or with an invalid `office.yml`, it says what is missing in one line and exits. Once it listens it opens the office in the default browser; `agent-office --no-open` leaves the browser alone, for a server or a restart.

The office ships as the npm package `@agent-office/cli`, which provides the `agent-office` command. `yarn pack:office` builds it into `dist/agent-office-cli-<version>.tgz`, next to `dist/create-agent-office-<version>.tgz`, the wrapper `npm create agent-office` runs, which depends on the CLI at the same version and runs its setup. The CLI's package holds the built server and client, the starting agents, the plugin and its marketplace, at the same paths as in this repository, since the office finds its root as the folder holding `.claude-plugin/marketplace.json`. The shared `@agent-office/api` is bundled into the server's build, so the package depends only on published packages, the Claude Agent SDK and its Claude Code binary among them. In a workspace, `npm create agent-office` or `npx @agent-office/cli setup` installs it as a dev dependency with the workspace's package manager, adds the `agent-office` and `agent-office:setup` scripts and ignores `node_modules`; `AGENT_OFFICE_PACKAGE` installs another package instead, such as a packed file. Run from a checkout, as below, setup installs nothing.

The link points at this checkout, so a new build is picked up without linking again. It goes into the global folder of the Node that runs `npm`, so the command is there while that Node is the active one. A workspace that installs the office's packages can also run it as `yarn agent-office`.

The office runs at one address, `http://localhost:3500` unless setup saved another: it listens there, serves the page's build, `apps/client/build`, there next to the API under its prefix, and answers any other page route with the page's `index.html`. GitHub sends people back there after sign-in, so the GitHub App lists `<the office's address>/ooauth2/callback/github`, which setup prints. The page's files need no sign-in, since the page signs in through the API, but like the API they answer only a loopback host.

In development the page's dev server runs here with `yarn nx run @agent-office/client:start:dev`, on port 3000, and proxies the API to the office at `AGENT_OFFICE_URL`, from the environment or this repository's `.env`, or the default address. The page calls the API by relative paths, so it works the same both ways.

The workspace needs `.claude/office/office.yml` and the office plugin enabled, as [the workspace contract](02-workspace-contract.md) describes. The service refuses to start outside a workspace, or when its `office.yml` is invalid, naming what is wrong.

## Settings

`agent-office setup` asks for the office's settings in the terminal and saves them in the database. Run in a folder with no office yet, it first offers to make one, at the root of the git checkout it runs in, else of the Node monorepo, else in the folder itself: it writes a starting `office.yml` there, asks for the GitHub organization whose members may enter, and enables the office's plugin in `.claude/settings.json`. Each question shows the saved answer as its default, and secrets are typed without being shown. The office never reads the workspace's `.env`, which is the workspace's own, so its settings can't collide with the workspace's. For a server deployment, an environment variable under the office's own prefix overrides a saved setting:

| Setting                    | Asked as                                                                                       | Overridden by                       |
| -------------------------- | ---------------------------------------------------------------------------------------------- | ----------------------------------- |
| The office's address       | Where it runs and gets people back from GitHub; default `http://localhost:3500`, loopback only | `AGENT_OFFICE_URL`                  |
| The GitHub host            | `github.com`, or a GitHub Enterprise Server's host                                             | `AGENT_OFFICE_GITHUB_HOST`          |
| The GitHub App's client ID | Checked with GitHub, with the secret, before it is saved; unset, nobody can sign in            | `AGENT_OFFICE_GITHUB_CLIENT_ID`     |
| Its client secret          |                                                                                                | `AGENT_OFFICE_GITHUB_CLIENT_SECRET` |
| The agents' Claude sign-in | This machine's Claude Code login, or a token from `claude setup-token`                         | `AGENT_OFFICE_CLAUDE_TOKEN`         |

Which GitHub organization may enter is the workspace's to say, in `office.yml`, since it owns the repository.

## Where it is going

The office is becoming an app people install: its data moves into one SQLite database, `agent-office.db`; `agent-office setup` asks once for the workspace and the GitHub App; `agent-office` starts it and opens the browser, `agent-office --desktop` a Tauri window. The command carries its own Node. The steps are at the end of [the migration plan](03-migration-plan.md#after-the-move-an-app-people-install).

## Where it goes later

Today the office runs on a founder's machine against their checkout. The plan is to run it behind the team's VPN on a server with a checkout of its own, which this design already allows: the workspace is just a path, so on a server it is a mounted checkout. Each agent is planned to write to GitHub through a GitHub App of its own, committing through GitHub's API so commits are signed under the agent's name; the office will hold those Apps' credentials, never a person's token or signing key.
