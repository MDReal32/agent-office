# Migration plan

This page is the step-by-step plan for moving the office's code out of the monorepo it was built in (the **source monorepo**) into this repository, keeping its git history, and then making it workspace-agnostic. The steps run in order; each ends in something that can be checked before the next starts. The source monorepo is also the first **test workspace**, so the office is proven against it before anything is removed there.

The commands use two placeholders: `$SOURCE` is the path of a checkout of the source monorepo, and `$SOURCE_URL` its clone URL.

## 1. Prerequisites

Install `git-filter-repo` (`brew install git-filter-repo`), use Node 26, and use the same Yarn version as the source monorepo (its `packageManager` field), so the lockfile and the Nx setup carry over without surprises.

## 2. Filter a fresh clone

`git filter-repo` refuses to run on a working checkout, and it rewrites everything it touches, so it runs on a fresh clone in a scratch folder, never on `$SOURCE`.

```bash
git clone --no-local "$SOURCE_URL" /tmp/office-filtered
cd /tmp/office-filtered
git filter-repo \
  --path apps/server/office/ \
  --path apps/client/office/ \
  --path libs/office-api/ \
  --path .claude/hooks/office-activity/ \
  --path-rename apps/server/office/:apps/service/ \
  --path-rename apps/client/office/:apps/page/ \
  --path-rename libs/office-api/:libs/api/ \
  --path-rename .claude/hooks/office-activity/:plugin/hooks/office-activity/
```

Every file the office has today was created under one of these four paths or moved between them (the shared event and floor-plan types moved from the service into the API library), so these paths keep the whole history of the code; check it with `git log --stat` on a few files. Commits that touched nothing else survive whole; commits that also touched other parts of the monorepo keep only their office part. Rewritten commits lose their signatures, which is expected. Check `git filter-repo --help` for the installed version before running, and in particular how it treats signed commits.

The office's docs pages and its job record (the handoffs) stay behind on purpose: they describe the office as part of the source monorepo. Read them there as source material for the decisions, and write this repository's own docs instead of carrying them over.

## 3. Join it with this repository

This folder already holds the plan. Make it a repository, commit the plan, then merge the filtered history in as an unrelated history:

```bash
cd ~/Projects/agent-office
git init -b master
git add README.md CLAUDE.md docs && git commit -m "docs: plan the standalone agent office"
git remote add filtered /tmp/office-filtered
git fetch filtered
git merge --allow-unrelated-histories filtered/develop
git remote remove filtered
```

The two trees don't overlap, so the merge has no conflicts. Creating the GitHub repository and pushing to it is a founder's call; ask first.

## 4. Scaffold the workspace around the code

Add the root files the projects need: `package.json` (Yarn workspaces over `apps/*`, `libs/*` and `plugin`, Node 26 in `engines`), `nx.json`, `biome.json`, `tsconfig.base.json`, `.gitignore`, `.editorconfig` and `.env.example`. Copy each from the source monorepo and trim it to what these projects use, rather than generating new ones, so the settings the code was written against stay the same.

## 5. Make it build on its own

Rename the packages to `@agent-office/service`, `@agent-office/page` and `@agent-office/api`, and their imports with them. Replace the two dependencies on other source-monorepo libraries: copy the HTTP headers setup into the service, and give each project a plain Vite config in place of the shared Vite helper. Drop the source monorepo's dependency entries that no longer apply, run `yarn install`, and then:

```bash
yarn nx run-many -t build lint test
```

Everything that passed in the source monorepo must pass here before the next step. This step changes no behaviour.

## 6. Make it workspace-agnostic

Replace each hardcoded assumption with the [workspace contract](02-workspace-contract.md):

| Today                                                               | Becomes                                                   |
| ------------------------------------------------------------------- | --------------------------------------------------------- |
| `findWorkspaceRoot(process.cwd())` searching for `nx.json`          | The nearest folder holding `.claude/office/office.yml`    |
| The coordinator's person file and model in `session/const.ts`       | `coordinator` in `office.yml`                             |
| The coordinator and agent instructions naming the workspace's paths | The office's generic text plus `coordinator.instructions` |
| The assistant's person file path                                    | `assistant.person` in `office.yml`                        |
| The room of each department in `floor-plan/const.ts`                | `rooms` in `office.yml`                                   |
| The GitHub organization in `auth/const.ts`                          | `sign-in.github-org` in `office.yml`                      |
| The HR role's writable directories, programs and queue              | `writers` in `office.yml`                                 |
| History under the workspace's `.claude/office/history`              | `OFFICE_DATA_DIR`                                         |
| The admin panel's `ADMIN_EMAIL` and `ADMIN_PASSWORD`                | GitHub sign-in only; the first person in is superadmin    |
| The hook's session marker named after the workspace                 | `AGENT_OFFICE_SESSION`                                    |

Load `office.yml` once in the `workspace` module, validate it with zod, and inject the parsed settings where the constants are used today, so the modules change only in where their values come from. Keep the tests passing at each replacement, and add tests for the loader's errors. When this step is done, a search of the tree for the source monorepo's name finds nothing.

## 7. Build the plugin

Check Claude Code's plugin documentation for the installed version first: the plugin manifest, how a plugin declares hooks and refers to its own scripts, the marketplace file, and how a workspace adds a private GitHub marketplace and enables a plugin from it. Then turn `plugin/` into the plugin, with the hook registered on the five events listed in the [workspace contract](02-workspace-contract.md#the-plugin), and add the marketplace file to this repository. The hook's own code keeps working as it does; only its marker and its address variable are renamed.

## 8. Serve the page from the service

Make the built office one process: the service serves the page's build with Express's `static()` on its own port, 3500, keeps the API under its prefix, and answers other page routes with the page's `index.html`. Development keeps the page's Vite dev server on port 3000 with its proxy. Move the ports from 3010 and 3510 to 3000 and 3500 in the configs, `.env.example` and the hook's default address. Check that the built page signs in, streams events and loads images from port 3500 alone.

## 9. Prove it against the test workspace

In the test workspace, on a branch of its own and following that repository's own rules: add `.claude/office/office.yml` and the coordinator instructions file, enable the plugin, and keep the old in-repo hook switched off for the test so sessions don't report twice. Run `agent-office` inside it, and check that the office looks and behaves as it did: the rooms and desks, a chat with the coordinator, a directly addressed agent, a writer request waiting for a clean checkout, and a Claude Code session started by hand in the workspace showing up through the plugin.

## 10. Remove the office from the source monorepo

Once step 9 passes, one pull request in the source monorepo, following its rules for branches, docs and records, removes what moved: the three projects and their lockfile entries, the hook and its five entries in `.claude/settings.json`, the two `.claude/launch.json` entries, the office lines in `.env.example`, the history folder's ignore line, and the docs pages about the office, keeping one short page that says the office is a separate project and how to enable it. The `office.yml` and coordinator instructions from step 9 land in the same pull request. Changes to that repository's real `.env` are a founder's to approve.

## After the move: an app people install

Once the office runs from this repository against the test workspace, it becomes an app people install and start with one command, instead of a checkout they configure by hand. `agent-office` is a placeholder for the command's name. Each step ends in something that can be checked, like the steps above.

## 11. Keep the office's data in SQLite

Replace the files in `OFFICE_DATA_DIR` with one SQLite database, `agent-office.db`, through Node's built-in `node:sqlite`. It holds the superadmin, the chat history, the coordinator's and each agent's saved Claude Code session id, the chat images as blobs, and the settings the setup step asks for. A schema version table and plain SQL migrations run at start. `OFFICE_DATA_DIR` goes away. On first start, any `data/` folder left from before is imported once, so the superadmin and the history carry over. Tests run against an in-memory database.

## 12. Add the setup command

`agent-office setup` runs once, in the terminal, before the office first starts, and again whenever a setting has to change. Each question shows the current answer as its default, so running it again changes only what is typed in. It:

| Step | What it does                                                                                                                                                                                                                                                                           |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | Finds the workspace, the nearest folder holding `.claude/office/office.yml`. When there is none, it offers to make one at the root of the git checkout it runs in, else of the Node monorepo, else in the folder itself, and writes a starting `office.yml` there                      |
| 2    | Creates `agent-office.db` in the workspace's root, or opens it and runs its migrations                                                                                                                                                                                                 |
| 3    | Adds `agent-office.db` to the workspace's `.gitignore`, when the workspace is a git checkout                                                                                                                                                                                           |
| 4    | Asks for the office's address, then the GitHub host: `github.com`, or the address of a GitHub Enterprise Server                                                                                                                                                                        |
| 5    | Asks for the GitHub organization whose members may enter, and keeps it in `office.yml`                                                                                                                                                                                                 |
| 6    | Says which callback URL and permission the GitHub App needs, then asks for its client ID and client secret                                                                                                                                                                             |
| 7    | Checks the client ID and secret against that host                                                                                                                                                                                                                                      |
| 8    | Asks for the owner's own Claude credential: this machine's Claude Code login, or a token from `claude setup-token`. It pays only for the owner's own work; everyone else adds their own after signing in, as [the product](05-product.md#each-persons-own-claude-credential) describes |
| 9    | Writes the office's starting agents, HR for now, into the workspace's agents folder, leaving an agent file that is already there as it is                                                                                                                                              |
| 10   | Enables the office's plugin in the workspace's `.claude/settings.json`, with this checkout as its marketplace, unless the workspace already lists them                                                                                                                                 |
| 11   | Saves the answers in the database and says how to start the office                                                                                                                                                                                                                     |

The GitHub organization stays in the workspace's `office.yml`, since the workspace decides who may enter. The settings `.env` holds today move into the database, so the office has no `.env` of its own once this step is done, and it no longer reads the workspace's; an environment variable under the office's own `AGENT_OFFICE_` prefix still overrides a setting, for a server deployment. The secrets are stored in the database as they are, and the database file is readable only by the user who created it.

### Later: a modern terminal look for setup

Setup works, but its questions are plain lines read with Node's `readline`, which look dated. The plan, not started, is to draw them with ratatui when setup moves to Rust in step 14; it replaced Clack (`@clack/prompts`), the first choice. The table says what each part becomes.

| Part             | Today                                                     | Drawn anew                                                                                     |
| ---------------- | --------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| The run          | Lines printed one after another                           | A frame that opens with `agent-office setup` and closes with how to start the office           |
| A question       | `Office address [http://localhost:3500]:`, its hint above | The question with its hint dimmed below it, and the saved answer filled in, ready to edit      |
| A wrong answer   | A message, then the question again                        | The message under the field, which stays open                                                  |
| A secret         | Typed unseen, with `[saved]` as its hint                  | Masked as it is typed, with "Enter keeps the saved one"                                        |
| A choice         | A numbered list, answered with a number                   | A list chosen with the arrow keys                                                              |
| The GitHub App   | The callback URL, permission and organization as lines    | A note box headed "GitHub App" holding the three                                               |
| Checking the App | "Checking them with github.com…", then a line             | A spinner that ends as accepted or refused                                                     |
| Files written    | Plain lines                                               | Success lines, and a warning for an `AGENT_OFFICE_` variable that overrides a setting          |
| Stopping         | Ctrl+C ends the reader                                    | Ctrl+C or Escape at any question stops setup with "Setup stopped", in the frame's closing line |

The steps already talk to the terminal only through a `Prompter`, so the change replaces the hand-written reader in `setup/utils` with one Clack prompter and gives the `Prompter` the calls above: a beginning and an end, info, success and warning lines, a note, a spinner, and an answer check on each question. Tests keep using a scripted prompter. The owner's own questions about the setup command are to be collected here before it starts.

## 13. Add the `agent-office` command

`agent-office` starts the service, which serves the built page and the API on one port, and opens the office in the default browser; `--no-open` leaves the browser alone. Without a finished setup, outside a workspace or with an invalid `office.yml`, it says what is missing in one line and points at `agent-office setup`. `agent-office --desktop` opens it in the desktop app of step 15 instead.

The office's package is `@agent-office/cli`, which provides the `agent-office` command; the unscoped name `agent-office` on npm belongs to another project. People start in their workspace with `npm create agent-office`, or `yarn create`, `pnpm create` or `bun create` with the same name: npm's convention runs the small `create-agent-office` package, which depends on `@agent-office/cli` at its own version and runs its `agent-office setup`; `npx @agent-office/cli setup` does the same. Setup installs the office there as a dev dependency, with the workspace's own package manager, npm, Yarn, pnpm or Bun, told by its lockfile or `packageManager`, creating a `package.json` when the workspace has none. It also adds two scripts there, `agent-office` running `agent-office` and `agent-office:setup` running `agent-office setup`, leaving a script of the same name the workspace already has as it is. From then on `npx agent-office`, or the scripts through the package manager, such as `yarn agent-office`, run that local copy, pinned in the workspace, so everyone who clones it runs the same version. Installing it globally still works, but nothing needs it. The package manager brings the office's dependencies like any package's, the Claude Agent SDK and the Claude Code binary it runs among them, so a machine needs Node 26 and nothing else. The package holds the built service and page, the starting agents and the plugin, and is checked by packing it, running setup from the packed file in an empty folder, and starting the office from the copy setup installed there. Publishing it under the `@agent-office` scope needs the npm organization of that name.

## 14. Rewrite the server in Rust

The server moves from NestJS to Rust, as [the decisions](04-decisions.md) say, so the office runs as one native executable without Node. The Rust server replaced the Nest one in `apps/server` after the second group below; the groups after it are ported there from the Nest code at commit `c7da562`, the last one that holds it, read with `git show c7da562:apps/server/src/<path>`. Each module answers the same API the page and the hook call, with its tests carried over: the Vitest specs become Rust unit tests, and the e2e tests become tests that send requests to the axum router. Nx knows the crate through the `@monodon/rust` plugin, which finds it in the root Cargo workspace and names the project after its Cargo package, `agent-office`; its `project.json` runs the plugin's build, check, Clippy, test and run executors, with Cargo's output in `dist/target`, and `cargo fmt --check` before Clippy, so `yarn nx run-many -t build lint test` covers it. Check each crate's installed version and docs before using it.

| Order | Modules                                                   | What it takes                                                                                        |
| ----- | --------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| 1     | The command, workspace, database, settings, page, headers | clap, the same SQLite schema and migrations through rusqlite, serving the built page and its headers |
| 2     | Access, auth, GitHub                                      | Signing in with the GitHub App, the access tokens, the organization check                            |
| 3     | Floor plan, roster, history, limits, events, activity     | The office's state, the event stream and the hook's reports                                          |
| 4     | The Claude Code client, then sessions and hiring          | The stream-json protocol, against the binary of the pinned version, then the agents on top of it     |
| 5     | Setup and launch                                          | Setup's questions in ratatui, the local install, the browser, Claude Code's download                 |
| 6     | The hook                                                  | `agent-office hook`, replacing the Node hook in the plugin                                           |

Until the last group is in, the office doesn't run end to end: the page signs in, but the rooms, the agents and setup come back group by group. Group 5 brings back `yarn pack:office`, packing the executable per platform, and the test workspace runs the office again once every group passes its tests.

## 15. Add the desktop app

A Tauri app opens the office in a window of its own. It starts the installed office when the window opens and stops it when the window closes, so the desktop app is the same office as the browser one. Check Tauri's docs for the installed version before writing it, in particular its sidecar and its bundling for macOS, Windows and Linux. Building it needs Rust, which only the people who build the app need, not the people who run it.
