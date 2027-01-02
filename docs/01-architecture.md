# Architecture

This page describes the agent office: its packages, how it runs in a workspace, how it is released, and what it is configured with. [The migration plan](03-migration-plan.md) says how the code got here and what is still to come.

## Packages

The repository is an Nx workspace on Yarn: `yarn nx run <project>:<target>`, Biome for linting and formatting, Vitest for tests, Vite for builds. The server is a Rust crate in a root Cargo workspace, which Nx runs through `@monodon/rust`: Cargo builds and tests it, Clippy lints it and rustfmt formats it.

The page's specs run in Node. One that renders a component or a hook asks for a browser's DOM in its first line, `/** @vitest-environment happy-dom */`, and renders with React Testing Library.

| Path          | Package                | Moved from                      | What it is                                                                         |
| ------------- | ---------------------- | ------------------------------- | ---------------------------------------------------------------------------------- |
| `apps/server` | `agent-office` crate   | `apps/server/office`            | The Rust service on axum: runs the agent sessions and serves the API and the page  |
| `apps/client` | `@agent-office/client` | `apps/client/office`            | The React page with the three.js office, the chat and the desk panels              |
| `libs/api`    | `@agent-office/api`    | `libs/office-api`               | The HTTP contract both share: auth, events, floor plan, limits, messages, activity |
| `plugin/`     | `agent-office` plugin  | `.claude/hooks/office-activity` | The Claude Code plugin a workspace enables; its hook reports sessions              |

`apps/server/starting-agents` holds the agents the office starts a workspace with, which setup writes into the workspace's agents folder: HR, and the coordinator, or the master coordinator in an office home; and `apps/server/agent-templates` the roles a new agent can start from, which are written there only when one is saved. Both are written with variables such as `{{country}}`, which the `company` module fills in, and without a look, which the `roster` module generates for each person. `libs/api` is internal to this repository and is never published. The service's one dependency on another library of the source monorepo, its HTTP headers setup (Helmet and CORS, about twenty lines), lives in the service's own `http_headers` module, and the source monorepo's shared Vite helper is replaced by the office's own Vite configs.

## The service

The service has a module for each of its concerns:

| Module                     | Does                                                                                                                                                           |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `workspace`                | Finds the workspace it runs inside, the nearest folder holding `.claude/office/office.yml`, and loads its `office.yml`                                         |
| `company`                  | Works out the company's country, language, currency, weekend and people's names from `office.yml` or the computer's time zone, for the agents the office ships |
| `brief`                    | Has Claude study each repository's company and write its brief, keeps the founders' answers and edits, and tells the page how far a study is                   |
| `floor_plan`               | Builds the rooms and desks from `office.yml`'s rooms and the agent files' departments, and again whenever the office changes them                              |
| `session`                  | Runs the coordinator and directly addressed agents as Claude Code processes, with the workspace as `cwd`; the tool-approval gate and the writer queue          |
| `checkout`                 | Reads the workspace's git state for the writer queue's clean-checkout condition                                                                                |
| `activity`                 | Receives the plugin hook's reports and turns them into office events                                                                                           |
| `events`                   | The event stream the page subscribes to                                                                                                                        |
| `office`                   | Chat messages, founder desks, images                                                                                                                           |
| `roster`                   | The rooms in `office.yml` and the agent files on the page: anyone's new agents, the superadmin's changes, Claude's drafts, and the office's own agent tools    |
| `auth`, `github`, `access` | GitHub sign-in limited to one organization or a home's owner, the superadmin (the first person to sign in), which hosts are answered                           |
| `database`                 | The office's SQLite database, `agent-office.db` at the workspace's root, and its schema migrations                                                             |
| `settings`                 | The settings `agent-office setup` saved in the database, read at start, with an `AGENT_OFFICE_` environment variable overriding each                           |
| `launch`                   | `agent-office` itself: refuses to start before setup has finished, holds the workspace's lock, serves the office, starts it in the background and stops it     |
| `multirepo`                | `agent-office --multirepo`: makes a folder an office home or moves a repository into one, and puts everything back when a step fails                           |
| `setup`                    | `agent-office setup`, the terminal questions that save those settings, create a missing `office.yml`, enable the plugin and write the starting agents          |
| `history`                  | Keeps the chat, its images and the saved session ids between restarts, in the database                                                                         |
| `limits`                   | The subscription's usage limits                                                                                                                                |
| `hiring`                   | Opens the pull request that adds a new agent, with HR's words, and seats the agent as being hired until its file is in the workspace                           |
| `claude`                   | The client for Claude Code: downloads the pinned version, starts its processes and speaks their stream-json protocol                                           |
| `mcp`                      | The tools the office gives its agents, served to Claude Code over that same protocol                                                                           |
| `work`                     | The office's own work: plans, builds, reviews, tests and releases features by itself, and talks with the owner in the chat and Discord                         |
| `hook`                     | `agent-office hook`, which the plugin runs: reads a session's event and reports it to the open office                                                          |
| `http_headers`, `page`     | The security headers on every answer, and the page's build, held in the executable                                                                             |

Agent sessions sign in to Claude with a person's subscription, not an API key, so their use counts against that subscription: with the token setup saved, when it chose one, and otherwise with the Claude Code login of the machine the office runs on. The office drops a `CLAUDE_CODE_OAUTH_TOKEN` left in its environment, so the agents never sign in with one setup didn't choose.

### Claude Code

The office runs Claude Code itself, not an SDK. Each release of the office pins one version of it; the first time an agent is needed the office downloads that version for the machine, about 340 MB, checks it against the release manifest's SHA-256 and keeps it in `~/.agent-office`, once per machine. The page says so while it downloads.

A Claude Code process runs only while it has something to do. The coordinator's and each agent's process ends after two minutes without work, and the next message resumes the same conversation in a new one, so an office nobody talks to is one small native process. The plan's limits come from a running session; when none runs the office starts Claude Code for about a second to ask, at most every ten minutes and only while a page is open.

## Running it

The office runs inside its workspace, the way git runs inside a repository: `agent-office` is started in the workspace and finds the nearest `.claude/office/office.yml` from the folder it is started in. No setting names the workspace.

| Command                    | What it does                                                                                         |
| -------------------------- | ---------------------------------------------------------------------------------------------------- |
| `agent-office setup`       | Asks for the office's settings and prepares the workspace; run it again to change them               |
| `agent-office`             | Serves the office in the terminal, logging there, until Ctrl+C                                       |
| `agent-office start`       | Starts it in the background, waits until it is open, and ends; when it already runs, opens the page  |
| `agent-office stop`        | Stops the office that runs in this workspace                                                         |
| `agent-office reading`     | Counts what the builders took in before their first change, from Claude Code's transcripts; `--days` |
| `agent-office --multirepo` | Serves the office of an [office home](#an-office-home), and makes the folder one first when it isn't |
| `--host`                   | With any that starts the office: opens it to the local network too, and prints the addresses there   |

The office opens in the default browser; `--no-open` leaves the browser alone, for a server or a restart. It starts only once setup has finished, with a GitHub App saved or given by `AGENT_OFFICE_` variables and the GitHub organization in `office.yml`; otherwise, and outside a workspace or with an invalid `office.yml`, it says what is missing in one line and exits.

In a workspace the package manager runs it: setup adds the scripts `agent-office` (`agent-office start`), `agent-office:stop` and `agent-office:setup`, so `yarn agent-office` opens the office and leaves no package manager or Node process behind.

While it runs, the office keeps three files in the workspace's `.claude/office/run`, which git ignores: `lock`, held so a workspace has one office however often it is started, `pid`, which `stop` reads, and `hook`, which holds the open office's name. The plugin's hook finds the file of that name in `~/.agent-office/offices`, with the office's address, its executable, the key its reports need and its workspace, drawn anew at each start and readable only by the person who runs the office. An office in the background logs to `office.log` there: each start writes on in it, and one over 1 MB becomes `office.old.log` first. The coordinators and every agent at work read both with the tool `read_log`, without secrets, and a project's agents without what is about the others. An agent somebody writes to directly has it too, unless its own file leaves such tools out.

The office runs at one address, `http://localhost:3500` unless setup saved another. It is plain HTTP, on this machine only unless the address says otherwise: the office listens on both loopback addresses, `127.0.0.1` and `::1`, since `localhost` may mean either, and answers only requests for a loopback host, and none that a web page of another site sends. It serves the page there next to the API under its prefix, and answers any other page route with the page's `index.html`, but a file the page doesn't have with a 404. To open it from a phone or another computer, start it with `--host`: it then listens at every address this machine has in the local network too, and at its Tailscale address, which the owner's own devices reach from anywhere, and prints each one at start. Another VPN's address is left out. The addresses are found anew at every start, so the office is started again after this machine changes networks. For one that stays, give setup this machine's address there instead, such as `http://192.168.1.20:3500`. Either way it answers requests for those addresses only, everyone still signs in with GitHub, and the hooks go on reporting over `localhost`. GitHub sends people back to the address they opened the office at, so the GitHub App lists `<the office's address>/ooauth2/callback/github`, which setup prints, and `--host` for the addresses it adds, and `http://localhost:3500/ooauth2/callback/github` too when somebody also opens it on this machine. The page's files need no sign-in, since the page signs in through the API.

A content policy lets the page load from and send to the office alone, so nothing an agent writes in the chat can make it call another address: a linked image is shown as a link and never loaded.

### An office home

An office home is a folder that holds repositories next to the office's own files, instead of the office's files inside a repository. The home's coordinator is the master: it talks with the owner and passes each instruction to the coordinator of the repository it is for, which decides who there does what. While there is only one repository, that coordinator does both jobs. How each repository is worked on is in [its own `office.yml`](02-workspace-contract.md):

```text
<home>/
├── office.yml      the office's config, with `multirepo: main:` naming the project a migration moved in
├── .gitignore      .env, worktrees/, .state/
├── .claude/        the home's own agents, and the rule that each repository keeps its own rules
├── .state/         the database with the queue, chats and ideas, the running office's files, and in `disconnected/` the repositories taken out
└── repos/<name>/   a repository, a submodule with `ignore = all`
```

`agent-office --multirepo` looks at the folder it is started in:

| Folder                                                 | What happens                                                                                                                                          |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| An office home, or a folder inside one                 | The office starts                                                                                                                                     |
| Empty, not counting `.DS_Store`, `.idea` and `.vscode` | It becomes a home, setup asks for what is missing, and the office starts                                                                              |
| A git repository                                       | It asks once whether to migrate. *No* starts the office as `agent-office` does; *Yes* moves the repository and starts the office, asking nothing more |
| Anything else                                          | It refuses and changes nothing                                                                                                                        |

A migration goes through these steps:

1. When an office runs there, its agents are paused, save their work and write their handoffs, and the office stops.
2. Everything in the folder, `.git` and `.env` included, is moved to `repos/<name>`. The files are renamed, not copied, so their content, rights and times stay.
3. The home gets its `office.yml`, `.gitignore`, `.claude/rules/projects.md` and `.state/`, and the database moves into `.state/`.
4. The home becomes a git repository with one commit, and the project its submodule, at the last commit that is on the project's remote. A project without one there becomes a submodule at the first start after it has one.
5. `git worktree repair` tells the project's worktrees where it is now, and the office opens.

Each change is written to a journal in `.agent-office-migration` before it is made. When a step fails, the office can't open, or the person presses Ctrl+C or closes the terminal, the journal is undone from its end, and an office that ran before runs again. After a crash or a power cut the folder keeps its journal: `agent-office` refuses to start there, and `agent-office --multirepo` puts everything back before it does anything else.

It refuses a repository that couldn't work after the move: a linked worktree or a submodule, one that holds the person's home folder, one whose remote is a relative path, and any while `GIT_DIR` or a variable like it is set.

What is bound to the old path outside the folder stays there. The office's own conversations are carried over; the person's own Claude Code sessions in the repository are not, and a plugin installed there with `--scope project` has to be installed again in `repos/<name>`. A package manager finds the office's command only inside the project, so `npx agent-office` is run in `repos/<name>`, from where the office finds its home.

Taking a repository out of a home goes through these steps, and deletes nothing:

1. Its entry leaves `office.yml`. The comments and the other entries stay as they were, and the `repos` key goes with the last entry.
2. Its submodule leaves the home's git: the index, `.gitmodules` and `.git/config`.
3. Its folder is moved to `.state/disconnected/<name>`, or to `<name>-2`, `-3` and so on when that name is taken there.
4. When the home kept its git folder in `.git/modules/<name>`, that folder is moved in as its `.git`. The kept folder is then a whole repository on its own, with its uncommitted files and its `.env`, and `git worktree repair` tells its worktrees where it is now.
5. The home gets the commit `chore: disconnect <name>` when something is staged there and all of it is the office's own: `office.yml`, `.gitmodules` and `repos/<name>`. When anything else is staged too, there is no commit and the office's changes stay staged. When nothing is staged, there is no commit either: that happens when the repository's connect was never committed, so taking it out leaves the home as its last commit has it.

In a home that is no git repository, steps 2 and 5 are skipped. Steps 1 to 4 go through the same journal, so one of them that fails puts back `office.yml`, the submodule and the folder in `repos/`. Step 5 comes after the journal is ended, when nothing can be put back any more: a commit that can't be made is written to the office's log, and the repository stays out. Only the owner deletes a kept folder.

A repository whose folder holds its own `.git` folder is moved as it is, with any submodules it has. Before anything changes, the office refuses a repository:

- whose `repos/<name>` is missing, or is a file or a link instead of a folder;
- whose folder has nothing called `.git` in it;
- whose `.git` is a link, or a file that doesn't point to the home's `.git/modules/<name>`. That place has to be a folder, not a link to one;
- whose `.git` file points there while `.git/modules/<name>/modules` exists. Git keeps the history of the repository's own submodules there, with paths that would break after the move;
- whose name `office.yml` doesn't have under `repos`.

Git itself refuses to take a submodule out of the home's index while `.gitmodules` has changes that aren't staged, and everything is put back then too.

While the office runs, a repository is taken out through a request for its name, which only the superadmin sees and answers, under `/v1/disconnection`. Only the coordinator who talks with the owner makes one, with its tool `disconnect_repository`, when the owner [asks in the chat](06-own-work.md#talking-with-the-owner). The tool is refused unless the owner was the last to write to that coordinator. The request holds what the owner decides by: the repository's name and GitHub address, how many of its features are unfinished, how many of its agents are at work, and the folder it will be kept in. Asking changes nothing, and neither does a no. The office asks nothing, and says why, in the first of these cases that holds:

1. The office's `office.yml` is not the one at an office home's root. An office of one repository has no service for this at all: it is made only where `office.yml` has `office` or `repos`. Such a home has it also with no repository left, and after a start with none.
2. The name is what `multirepo: main` has after `repos/`. That repository's settings are in the home's own `office.yml`.
3. `office.yml` can't be read.
4. The name is no key of `repos` in `office.yml`. The refusal lists the keys.
5. The office's records can't be read.
6. A request to connect a repository or to take one out is there already. While that one is under way, the refusal says to wait. While it waits for the owner's answer or shows a failure, the refusal says to answer its window first.

Names are compared without regard to upper and lower case. A request to connect a repository is refused as in the last case while one to take a repository out is there. After the owner's yes:

1. The repository's agents at work are told to save, and nothing new starts in its projects. This hold is the office's own, not the owner's pause: it is kept in memory alone, and it is lifted however the try ends. The request counts the agents still at work.
2. Until the last of them has stopped, the owner can call it off. Nothing on disk has changed then, and the repository's work goes on.
3. The office then waits until the coordinator who talks with the owner has ended the answer that is under way, whoever it is for, but five minutes at most. With one repository in the home that coordinator works in the repository's folder, where the next step would end it in the middle of the answer. The owner can still call it off during this wait.
4. Before the folder moves, the office ends every program but itself whose working folder is `repos/<name>` or inside it: it sends TERM, and two seconds later KILL to those still there. That includes the owner's own terminal or dev server there. Then the steps above take the repository out. From here on it can't be called off.
5. The office reads the home again, and every open page gets the rooms, the agents and the brief without the repository. Nothing is restarted.
6. The owner is told in the chat where the folder is kept, and that only they delete it.

When a step fails before the journal is ended, everything is put back, the repository's work goes on, and the request shows the problem until the owner says yes again or no. The journal is ended once the folder is moved and the office has read the home without the repository. Nothing fails the request after that, since nothing can be put back. When the rooms and agents can't be read a second time to show them, the office writes that to its log, as it does when the home's commit can't be made. The owner is still told where the folder is kept, and the request ends as after any other disconnect. The pages keep the repository's rooms and agents until the office's look at its files, every ten seconds, can read them again. When the office stops in the middle, its next start puts everything back before anything else, as after a migration that was cut short. An [update of the office](06-own-work.md#its-own-updates) waits while a repository's agents save and while it is taken out.

On the page the request is a window over the office, on every page the superadmin has open. No other desk's page reads the request. The window always names the repository with a link to it on GitHub, and then shows what its state needs:

- While it asks: the unfinished features, the agents at work, the folder the repository will be kept in, and what a yes does: the agents at work save and stop, the repository's agents leave the office, and every program running in its folder is ended. The buttons are “Yes, disconnect it” and “No”.
- While the agents save, and while the office waits for the coordinator's answer: how many agents are still at work, and “Call it off”.
- While the repository is taken out: that it is, and nothing to press.
- After a failure: the problem in the office's own words, “Try again” and “Close”.

After the yes the window says nothing of its own about the home's files. What was changed or put back only the office knows, so its problem is shown as it is. That problem also says when putting everything back stopped too. The office says it in plain words. A folder that can't be kept names both places from the home, such as `repos/shop` and `.state/disconnected/shop`, and says why: the office isn't allowed to change them, the disk can only be read or is full, or they are on different disks. When another repository is being moved or connected in the home at the same time, the problem says so and to try again in a moment. Any other problem with a file, `office.yml` or git says that the office's log tells why. The system's own words, with full paths and error numbers, are only in that log.

Escape is the no of the state the request is in: the no itself, calling it off, or closing the failure. While the repository is taken out, Escape does nothing. The window closes only when the request is gone, so a browser that closes it on its own gets it opened again. The window sends one answer at a time. Once the office has taken one, the window sends nothing more until it has read a change of the request that the office announced after that answer, so Escape pressed several times quickly sends one no. When the office refuses an answer, the window says why and can be answered again.

With one repository left, its coordinator talks with the owner again, and with none left the home's own coordinator does. Either goes on in the same conversation, also when the folder it was held in is out of the office by then. The office knows that folder only while it runs.

The repository's features, tasks and chats stay in the database. Its unfinished tasks rest as they are: nothing starts them, and the status reply no longer names them. Its Discord channel moves to “archive”, as for any project the office no longer has.

### From a checkout

In development the page's dev server runs here with `yarn nx run @agent-office/client:start:dev`, on port 3000, and proxies the API to the office at `AGENT_OFFICE_URL`, from the environment or this repository's `.env`, or the default address. The page calls the API by relative paths, so it works the same both ways.

To run a checkout's office in a workspace, pack it and start its executable there. Setup run this way installs nothing in the workspace and points its plugin at the checkout:

```bash
yarn install
yarn pack:office
cd <the workspace>
<this repository>/dist/npm/cli-darwin-arm64/bin/agent-office setup
<this repository>/dist/npm/cli-darwin-arm64/bin/agent-office
```

## Releasing it

The office ships as npm packages, all at the version in `apps/server/Cargo.toml`. `yarn pack:office` builds them into `dist/npm`, a folder and a `.tgz` each:

| Package                        | Holds                                                                                                           |
| ------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| `@agent-office/cli`            | The `agent-office` command: finds the machine's executable and becomes it, so no Node process stays             |
| `@agent-office/cli-<platform>` | The executable for one platform, with the page, the starting agents and the hook inside; an optional dependency |
| `@agent-office/plugin`         | The Claude Code plugin                                                                                          |
| `create-agent-office`          | What `npm create agent-office` runs: the CLI's setup                                                            |

`yarn release` packs them and publishes each to npm after the ones it depends on. It first checks that somebody is signed in to npm, and skips a package already published at that version, so a release that stopped halfway is finished by running it again; `yarn release --dry-run` publishes nothing. The packages need the npm organization `agent-office`.

A release holds the platforms whose Rust targets are installed on the machine that packs it; macOS on arm64 and x64, Linux on arm64 and x64, and Windows on x64 are known. Building for another system also needs a C cross compiler for the bundled SQLite. A machine whose platform isn't in the release is told so by the command.

In a workspace, `npm create agent-office` or `npx @agent-office/cli setup` installs `@agent-office/cli` as a dev dependency with the workspace's package manager, adds the scripts and ignores `node_modules`; `AGENT_OFFICE_PACKAGE` installs another package instead, such as a packed file. No package has an install script.

The workspace needs `.claude/office/office.yml` and the office plugin enabled, as [the workspace contract](02-workspace-contract.md) describes.

## Settings

`agent-office setup` asks for the office's settings in the terminal and saves them in the database. Run in a folder with no office yet, it first offers to make one, at the root of the git checkout it runs in, else of the Node monorepo, else in the folder itself: it writes a starting `office.yml` there, asks for the GitHub organization whose members may enter, and enables the office's plugin in `.claude/settings.json`. In an office home it asks for no organization and no username: once GitHub accepts the App's client ID and secret, setup opens the browser for a first sign-in at the office's address, and whoever signs in there is the owner. The link works only with the secret in it, which the terminal alone shows. Each question shows the saved answer as its default, and secrets are typed without being shown. The office takes no setting from the workspace's `.env`, which is the workspace's own, so the two can't collide. For a server deployment, an environment variable under the office's own prefix overrides a saved setting:

| Setting                    | Asked as                                                                                                       | Overridden by                       |
| -------------------------- | -------------------------------------------------------------------------------------------------------------- | ----------------------------------- |
| The office's address       | Where it runs and gets people back from GitHub; default `http://localhost:3500`; this machine's only           | `AGENT_OFFICE_URL`                  |
| The GitHub host            | `github.com`, or a GitHub Enterprise Server's host                                                             | `AGENT_OFFICE_GITHUB_HOST`          |
| The GitHub App's client ID | Checked with GitHub, with the secret, before it is saved; unset, nobody can sign in                            | `AGENT_OFFICE_GITHUB_CLIENT_ID`     |
| Its client secret          |                                                                                                                | `AGENT_OFFICE_GITHUB_CLIENT_SECRET` |
| The agents' Claude sign-in | This machine's Claude Code login, or a token from `claude setup-token`                                         | `AGENT_OFFICE_CLAUDE_TOKEN`         |
| Discord                    | The owner's user ID, the server's ID and the bot's token, checked with Discord before they are saved; optional | nothing                             |

Which GitHub organization may enter is the workspace's to say, in `office.yml`, since it owns the repository.

## Where it is going

The office is an app people install; what is still to come is a desktop window, `agent-office --desktop`, the last step of [the migration plan](03-migration-plan.md#15-add-the-desktop-app).

## Where it goes later

Today the office runs on a founder's machine against their checkout. The plan is to run it behind the team's VPN on a server with a checkout of its own, which this design already allows: the workspace is just a path, so on a server it is a mounted checkout. Each agent is planned to write to GitHub through a GitHub App of its own, committing through GitHub's API so commits are signed under the agent's name; the office will hold those Apps' credentials, never a person's token or signing key.
