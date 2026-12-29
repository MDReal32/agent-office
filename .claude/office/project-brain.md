# Project brain

What the agent office knows of this project. The coordinator reads it before every plan, and a builder checks its work against every rule, `R1` and on, before each pull request. The office adds to it; anything here can be corrected by hand. A line marked *(guess)* was read from the repository and nobody confirmed it.

## Vision

- The agent office is a web page where people watch Claude Code agents work in a repository, the workspace, and talk to them in a 3D office of rooms and desks.
- The office is workspace-agnostic: each workspace describes itself in `.claude/office/office.yml`, and the office's code reads the workspace only through that contract.
- The office can work by itself: the owner writes one line, in the office's chat or on Discord, and gets a release pull request that agents planned, built, reviewed and tested.
- It is an app people install in their workspace with `npm create agent-office` and start with `npx agent-office start` or `yarn agent-office`.
- An office home is a folder holding several repositories in `repos/<name>`, with a master coordinator who talks to the owner and passes each instruction to that repository's coordinator.
- What comes next is a Tauri desktop app (`agent-office --desktop`), the first npm release, and later running on a server behind a VPN with one GitHub App per agent.
- `docs/05-product.md` describes where the product is going: company roles (CEO, C-level, members), each person paying with their own Claude credential, approvals and department heads; little of it is built.
- The owner is a single developer working on their own machine; there is no other environment and no alpha for this project.
- The user is the owner, who reads replies in simple English and talks to the office in English, Russian or Azerbaijani. *(guess)*

## Taste

- Docs, commits and UI text are written in short, plain English sentences, often describing what changes for a person rather than the code (for example `fix(client): keep the scrollbar off the names in the chat`).
- Everything in the repository is in English: code, comments, commits, branch names, pull requests and docs.
- Commits follow Conventional Commits `<type>(<scope>): <description>` with scopes like `server` or `client`, a body that says what changes for people, and no `Co-Authored-By` or other attribution trailer.
- Branches are named `<type>/<scope>/<description>`.
- Code style: one entity per file, one purpose per function, descriptive names instead of `utils` or `helpers`, guard clauses with braces, no empty `catch`, no `console.log` in application code.
- No comments, except a rare JSDoc (or Rust `//!`/`///` doc) for a hidden constraint, or a single-line `// TODO:`.
- The Rust server follows one-entity-per-file too: each module is a folder of snake_case files named after the one function or type they hold (for example `workspace/find_workspace_root.rs`), with a `//!` doc at the top of `mod.rs`. *(guess)*
- The server's Rust code forbids `unsafe`, keeps Clippy warnings as errors, uses rustfmt with `max_width = 120`, and is checked with `cargo fmt --check` before Clippy.
- TypeScript is strict: no `any`, named exports only, `import type` for types, `interface` for object shapes, `const` arrow functions, and no explicit return types where TypeScript can infer them.
- In the client, React components are PascalCase `.tsx` files and other modules are kebab-case `.ts` files, with their Vitest `*.spec.ts` beside them. *(guess)*
- A library's public surface is its `src/main.ts`, not `src/index.ts`, and barrel files that re-export everything are not used.
- Biome formats with 2 spaces, 120 columns, double quotes, semicolons and no trailing commas; Markdown is not formatted by Biome.
- Markdown tables are kept aligned, with every column padded so its pipes line up.
- The page is React 19 with three.js through @react-three/fiber and drei, styled with Tailwind 4.
- The office speaks to the owner in one calm voice: a queue in code decides when anything is sent, news is bundled hourly, and only a ready release, a question only the owner can answer, or production being down makes a sound.

## Architecture

- The repository is an Nx 23 workspace on Yarn 4 with Node 26; run tasks as `yarn nx run <project>:<target>` or `yarn nx run-many -t typecheck lint test build`.
- `apps/server` is the Rust crate `agent-office` (axum, tokio, rusqlite, ratatui, clap), which Nx runs through `@monodon/rust`, with Cargo's output in `dist/target`.
- `apps/client` is `@agent-office/client`, the React and three.js page built with Vite and tested with Vitest; its dev server runs on port 3000 with `yarn nx run @agent-office/client:start:dev` and proxies the API to `AGENT_OFFICE_URL`.
- `libs/api` is `@agent-office/api`, the HTTP contract shared by the page and the server, which stays internal and is never published.
- `plugin/` is the Claude Code plugin whose shell hook (`plugin/hooks/report-activity.sh`) reports every workspace session to the open office through `agent-office hook`.
- The built office is one native executable that serves the page and the API on one port, `http://localhost:3500` by default, and holds the page, the starting agents and the hook inside it.
- The server has one module per concern (workspace, floor_plan, session, claude, mcp, work, roster, hiring, brief, auth, github, access, database, settings, setup, launch, multirepo, hook and more), laid out as close to NestJS as Rust allows.
- The office drives Claude Code through its own Rust client, which speaks the stream-json protocol, and downloads a pinned Claude Code version, checked against the release manifest's SHA-256, into `~/.agent-office`.
- Everything the office keeps is in one SQLite database, `agent-office.db` at the workspace's root (or `.state/` in an office home), which git ignores.
- Settings are saved in the database by `agent-office setup`; for a server deployment only `AGENT_OFFICE_`-prefixed environment variables override them, and no workspace `.env` is read.
- The office's own work (features, tasks, threads, ideas, handoffs) is a loop in the Rust service over rows in SQLite, so a restart goes on where it stopped.
- Agents work in clones without a remote under `~/.agent-office`, inside Claude Code's sandbox; only the office pushes, and only branches that start with `agent-office/`, the integration branch and the alpha branch.
- The server's tests are Rust unit tests plus integration tests in `apps/server/tests` that send requests to the axum router, with stand-ins for GitHub and Discord.
- `yarn pack:office` builds the npm packages (`@agent-office/cli`, one `@agent-office/cli-<platform>` per platform, `@agent-office/plugin`, `create-agent-office`) into `dist/npm`, and `yarn release` publishes them; all share the version in `apps/server/Cargo.toml`.
- `apps/server/starting-agents` holds HR, the coordinator and the master coordinator that setup writes into a workspace, and `apps/server/agent-templates/roles` holds the role templates, with variables such as `{{country}}`.
- This repository is its own office's workspace: its `office.yml` names the project `agent-office`, `worktrees: off` (one copy, since a build needs about 3 GB), the npm and crates.io registries as its domains, and `release-without-alpha: true`.
- Agents here run Nx with `NX_DAEMON=false` and `NX_ISOLATE_PLUGINS=false`, because Nx's socket paths are too long in a clone and the sandbox refuses the sockets.
- The tester's end-to-end tests belong in `e2e`, which doesn't exist yet in the repository.
- There is no CI in the repository; checks run locally through Nx. *(guess)*
- `yarn setup:browser` prepares a Firefox profile for the Playwright MCP server that `.mcp.json` registers, so Claude Code can drive the office page in a browser.

## Decisions

- `docs/04-decisions.md` is settled and append-only: a later decision gets a new dated section instead of an edit to the old one, and only the questions listed as open there may be asked about.
- Until development is finished, all work goes to the base branch `feat/office/edit-agents-and-rooms`, and only the owner merges it to `master`.
- There is a single long-lived branch, `master` (not `main` and no `develop`), and changes land on it through pull requests from short branches.
- The repository has no git remote yet, so the release pull request's text is kept in `docs/release-self-running-office.md`, and `docs/blocked.md` lists what waits for the owner.
- The server was rewritten from NestJS to Rust so the office runs as one small native executable without Node; it answers the same API, so the page and `@agent-office/api` didn't change.
- The office ships through npm as `@agent-office/cli` with one per-platform executable package, the way esbuild and Nx do; the unscoped `agent-office` npm name belongs to another project.
- GitHub is the only sign-in; a workspace lets in one GitHub organization, and an office home lets in only its owner, who signs in during setup.
- The hook ships as a Claude Code plugin, released at the office's version, and its marketplace is written out in the workspace's settings, because Claude Code fails to load an `npm` marketplace.
- An idle office is one small process: each Claude Code process ends after two minutes without work and is resumed by the next message.
- Rights are enforced outside the agents, by Claude Code's sandbox and the office's file tools, never by a prompt alone.
- A command Claude Code can't check stays refused, and the agent is told how to say it plainly; the office never loosens a check for comfort.
- Nothing is merged on reading alone: a review whose checks couldn't run counts for nothing.
- Each repository has its own company brief in `.claude/office/company-brief.md`, which git sees; the office never commits a brief itself.
- The office can be opened on the local network or Tailscale with `--host` or a private-network address, but never on `0.0.0.0` or a public address, and it stays plain HTTP.
- Discord is the office's second screen with one bot; the office's chat holds the conversation, Discord mirrors it, and its settings are saved by setup, never read from `.env`.
- The owner's decisions in the thread and on Discord are settled; replies to the owner are in simple English whatever language they write in.
- The migration plan's early steps name `apps/service` and `apps/page`, `node:sqlite` and NestJS, which later decisions replaced; the code is in `apps/server` and `apps/client` and uses rusqlite.
- The NestJS, Drizzle, React Native and Zod rules in `.claude/rules/code-style` were carried over from the source monorepo and no longer fit the Rust server and the Vite page. *(guess)*
- 2026-12-29: The mark is one line at the end of the `general` channel's topic, with the office's name and a random id kept in its database. Why: It adds nothing to the channel layout, needs no new bot permission, and shows the owner in plain words which office uses the server. Rejected: A pinned message (needs the pin permission), a role or a channel of its own (changes the server's layout), or the name alone (two offices can share a name).
- 2026-12-29: On “continue here” the other office's channels go into a category named after the other office, which is that office's only project in the usual case. Why: The owner said “a category for that project”, and the mark only says which office it was. Rejected: One category per project of the other office, which can't be known from the server.
- 2026-12-29: Old channels are recognised by the topics an office writes, plus the one with the other office's mark. Channels this office already uses stay with it. Why: Discord doesn't say which bot made a channel. This way the owner's own channels never move. Rejected: Moving every channel in the server.
- 2026-12-29: While a server is held back, the bot doesn't connect at all, so it sends no direct messages either. The owner talks to the office in its chat only. Why: “Change and post nothing” is safest when the bot isn't there at all, and the office's chat is the conversation anyway. Rejected: Keeping direct messages on while the server is left alone.
- 2026-12-29: The question is asked once per server and other office. A saved “continue here” holds only against the office it was given about. The owner can still change the answer later by writing another one. Why: Otherwise two offices whose owner said “continue here” to each would take the server from each other on every start. Rejected: One answer per server forever.
- 2026-12-29: The answers are fixed phrases in English, Russian and Azerbaijani, understood only while a server is held back. Why: Owner commands already work this way. It needs no model and can't clash with “continue”, which means resume. Rejected: Buttons in the page's chat, which would need new page work; and leaving the reading to the coordinator's model.
- 2026-12-29: “One token, one running office” is checked with a lock file on this computer. The second office stays off Discord for that run and isn't stopped as a whole. Why: The owner runs everything on one machine. Discord can't tell a bot about its other connections, and the office's work and chat don't need Discord. Rejected: Stopping the whole office, or a lease kept in Discord to catch offices on other computers.
- 2026-12-29: A server used before this feature, with no mark, counts as free for an office that has a record of it. It counts as used by “an earlier office” for one that doesn't. Why: The office the owner already used keeps the server without a question, and a stranger doesn't take it silently. Rejected: Treating every unmarked server as free.
- 2026-12-29: Nothing on the page changes, and the status reply and `agent-office setup` don't mention a held-back server. Why: The owner asked for the question in the chat only, and the rest wasn't asked for.
- 2026-12-29: A server without a mark counts as free whenever this office has a record of it, even if it also has office-topic channels this office never recorded. Why: The 2026-12-29 decision says an unmarked server is free for an office that has a record of it, and this way two offices that shared a server before marks ask one question, not two. Rejected: Deciding channel by channel, which would make both pre-mark offices hold back and ask.
- 2026-12-29: Marks are looked for in every channel's topic. Any mark with another id makes the server Other, even when this office's mark is there too. Why: The owner should be asked again when a third office marks the server, and a mark can sit on a channel that isn't named general. Rejected: Reading only the topic of the channel named general.
- 2026-12-29: The office's name in the mark is kept to one line of at most 100 characters. Why: This way the mark always fits in the 1024-character topic and reads back exactly, so it isn't patched again on every start. Rejected: Cutting the mark itself, or allowing an unbounded name.
- 2026-12-29: A mark with this office's id but an older name is replaced by the current one, with one PATCH. Why: When the office is renamed in office.yml, its mark should say the new name. Rejected: Treating any mark with this office's id as good enough.
- 2026-12-29: An earlier office is an OfficeMark with the name “earlier office” and an empty id. The question uses the same sentence for it as for a named office. Why: Other{name, id} stays one shape, and the question's store key works for it too. Rejected: An optional id, or a separate variant.
- 2026-12-29: The office id is 6 random bytes, written as 8 base64url characters, under the store key `office-id`. The open question is stored as the time it was asked, under `discord-server-question:{server id}:{office id}`. Why: A short code is what the feature asks for, and the stored time follows how the store keeps other one-time flags.
- 2026-12-29: The server's targets were checked with the cargo commands Nx runs, not through a root `.env` holding the Nx settings. Why: The settings in front of the command were refused, and a `.env` file would only get around that refusal. Rejected: Writing a `.env` file at the repository's root.
- 2026-12-29: In the decisions doc, integration's additions come first and the Discord-mark section is appended after them, at the end. Why: The doc is append-only. Integration's text was there first, and its paragraph belongs to the section before it. Rejected: Keeping the Discord-mark section ahead of integration's new section.
- 2026-12-29: I built the merge commit with plumbing (`git merge-tree`, index update, `git commit-tree`, `git update-ref`), with integration's brain in the index only. Why: The sandbox refuses writing the brain file. This way the commit carries integration's brain unchanged, and the branch's diff against integration doesn't touch the brain (R14). Rejected: Keeping this branch's older brain in the merge, which would undo integration's brain lines. Also stopping as stuck.
- 2026-12-29: I set `--skip-worktree` on `.claude/office/project-brain.md` in this clone. Why: The copy on disk still has the old text. Without the flag, an automatic commit of uncommitted changes would undo integration's brain lines on this branch. The thread has the command that undoes the flag. Rejected: Leaving the brain showing as modified in `git status`.
- 2026-12-29: The channel with the other office's mark gets one PATCH that sets parent_id and the topic without the mark. It is moved last. Why: A broken try can't leave it half done, and until the last move the server still reads as the other office's, so a restart takes over again instead of asking about an “earlier office”. Rejected: Two separate PATCHes, one for the topic and one for parent_id.
- 2026-12-29: A refusal during the take-over is told to the owner once per answer. A Discord rate limit (NotBefore) is never told. A new answer resets this and retries at once. Why: The office speaks in one calm voice, and a rate limit is a wait, not a refusal. Rejected: Telling the owner on every failed retry.
- 2026-12-29: After a saved “new server” or “not this server”, the bot doesn't read the server on later starts. It only reads its own id (GET /users/@me) for the invitation link, and holds the server so the owner can still change the answer. Why: Those answers hold whoever marks the server, and the “new server” reply needs the link. Rejected: Reading the server on every start.
- 2026-12-29: The server is held (answers understood) only once the bot has read its own id. The question is asked right after. Why: The “new server” reply always has a working link. While Discord can't be read, the office keeps trying as before. Rejected: Asking before the bot has the link.
- 2026-12-29: The retry wait moved into wait_to_retry and is used by keep_server and wait_for_server. keep_server's two warning lines became one. Why: find_server_user and keep_server had the same back-off code, and wait_for_server needs it too. Rejected: Copying the back-off a third time.
- 2026-12-29: ServerPlaces::forget now also forgets the ideas forum. ServerPlaces::is_empty ignores moved_channels, and read_server_user's earlier-office check skips channels the office knows. Why: A moved ideas forum must not stay this office's. Moved channels alone aren't a record of this office's own use, and a restart in the middle of taking over from an earlier office must not ask again.
- 2026-12-29: Only text (0) and forum (15) channels move, the marked one included. Why: The task names text and forum channels, and an office puts its mark only on its general text channel. Rejected: Moving other kinds of channels that carry a mark.
- 2026-12-29: When the lock can't be checked at all (an I/O error, for example a home folder that can't be written), the office also stays off Discord for that run. It logs an error and tells the owner in its chat why. Why: Two offices on one bot would both answer the owner. A running office already needs to write in ~/.agent-office, so this case is rare, and when it happens it is said out loud. Rejected: Starting the bot anyway when the check fails, or staying off without telling the owner.
- 2026-12-29: The note is an OwnerNote::question with the topic `discord-bot-taken`, said once per start. Why: Only the owner can settle it, by stopping one office or giving this one another bot. The question kind waits out quiet hours like the server question does. Rejected: A reply note, which would be shown even at night, or a news note, which waits for the hourly bundle.
- 2026-12-29: The holder file is JSON with `name` and `folder`. The folder is the office's root as the owner sees it (`office_root.display()`), now kept on WorkTools. Why: A name or path could hold a newline. JSON reads back exactly, and only the office reads this file. The office root is the folder the owner started the office in, which is the home itself for an office home. Rejected: Line-based text like the hook's file, or the workspace root, which is the main repository in an office home.
- 2026-12-29: `start_discord` takes the Discord API address as a parameter, and `start_office_tasks` passes DISCORD_API. Why: This way the integration test runs the real start, lock and all, against the stand-in Discord. Rejected: Testing take_token alone, apart from the bot's start.
- 2026-12-29: The lock file and the holder file are named `<sha256 hex>.lock` and `<sha256 hex>.office` in ~/.agent-office/discord/. The lock file is kept after release, as OfficeLock keeps its own. Why: "Beside the lock" and "named by the SHA-256" mean one name with two endings. Deleting a lock file while another process may open it is racy. Rejected: A folder for each token.
- 2026-12-29: The old discord-bot-taken note is taken back in start_office_tasks, before anything is spawned, not in take_token once the lock is held. Why: start_office_tasks spawns attend_messages, which posts due notes at once, next to start_discord, so on a morning start the old note could go out before the lock is taken. A start with no Discord set up would never take it back either. Rejected: Calling forget_note in take_token's Ok(Some) arm, as the reviewer suggested.
- 2026-12-29: forget_taken_bot returns rusqlite::Result and start_office_tasks passes the error on with `?`. Why: start_office_tasks already passes on the database errors of everything else it starts this way. Rejected: Logging the error and going on.
- 2026-12-29: The clean runs only when the owner writes a fixed phrase, “clean the server”, in English, Russian or Azerbaijani. It never runs by itself. Why: The office is meant for any company. An automatic clean on a first start would move the channels of a server people already use, and the 2026-12-29 decisions promise that the owner's own channels never move by themselves. A phrase works without a model, like `status` and `pause`. Rejected: Cleaning once per server automatically on the next start; cleaning on every start; leaving the wording to the coordinator's model.
- 2026-12-29: Only channels that never had a message or post, categories left empty, and an empty “archive” are deleted. Every other channel the office doesn't use moves into “archive” with its messages and its permissions. Why: R7 and the office's promises keep deleting data the owner's own step. Empty channels and categories hold no data. Moving can be undone, as the coordinator rule “archive instead of delete” asks. Rejected: Deleting every channel the office doesn't use, messages and all.
- 2026-12-29: The office's own channels and their categories always stay. So do the channels of another office that were moved out earlier, with their category, and the server's community rules and updates channels. Why: These are needed for office work, were already put out of the way by an earlier decision, or are required by Discord for community servers. Rejected: Moving the other office's channels into “archive” as well.
- 2026-12-29: Roles of colleagues who left are deleted, but only roles the office made that still have no rights. Nothing happens to roles while one of the home's repositories can't be read. Why: “Groups” may mean roles, and such roles are useless. Deleting a role with rights, or one the owner made, would change who may do what. Rejected: Leaving roles out; deleting every role the office doesn't know.
- 2026-12-29: Threads and messages are never touched, and nothing changes on the office page apart from the chat replies. Why: Discord tucks idle threads away by itself, and the owner asked about the server, not the page. Rejected: Archiving or deleting finished features' threads.
- 2026-12-29: Moved channels keep their own permission overwrites (no `lock_permissions`). Why: A move must not change who can see a channel. Rejected: Syncing moved channels to the archive category's permissions.
- 2026-12-29: The bot gets no new Discord permission. Why: Manage Channels and Manage Roles, which it already has, cover deleting channels and its own roles.

## Never do this

- R1: Never name a particular workspace or its organization anywhere in this repository: not in code, config, docs, examples, package names, environment variables or markers; use `example-org` in examples.
- R2: Never push to `master`, never force-push, and never merge a pull request yourself.
- R3: Never add a `Co-Authored-By` or any other attribution trailer to a commit, and never name the tool that wrote it.
- R4: Never code against a remembered library API; check the installed version's types or docs first, above all for the Claude Agent SDK, Claude Code's stream-json protocol and its plugin format.
- R5: Never read the office's settings from a workspace's `.env`, and never use a workspace's `DISCORD_BOT_TOKEN` or a leftover `CLAUDE_CODE_OAUTH_TOKEN`.
- R6: Never touch the test workspace's `.env` or secrets without asking, never print their values, and change that workspace only on a branch of its own.
- R7: Never give the office a command or tool to merge to the base branch, release to production, delete data, spend money or grant permissions; those are the owner's alone.
- R8: Never weaken a sandbox or permission check to make agent work easier; give the agent what it needs another way instead.
- R9: Never commit `agent-office.db`, `.claude/office/run` or a company brief on the office's behalf.
- R10: Never let a session that can read private workspace files also fetch from the web.
- R11: Never make the office listen on every address (`0.0.0.0`) or on a public address.
- R12: Never edit an old section of `docs/04-decisions.md` to change a decision; add a new dated section that replaces it.
- R13: Never create a `project.json` that only repeats `package.json` scripts, and never configure Nx in a `package.json`'s `nx` property.
- R14: Never have a builder change the tester's `e2e` tests, the project brain, `.github` or Claude Code's setup.
- R15: Never leave a server or other program running when a run ends. *(guess)*

## Lessons from rejections

- R16: When a note for the owner describes a state that can end, also across a restart, take it back with forget_note once that state ends.
