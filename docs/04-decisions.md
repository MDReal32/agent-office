# Decisions

This page records what was decided on 2026-12-03, when the office was planned as a standalone project, with the reason for each choice and the alternatives that lost. The questions still open are at the end. A later decision that changes one of these gets its own dated section below rather than an edit of the old one.

## 2026-12-03: the office becomes its own project

**A standalone repository.** The office leaves the monorepo it was built in and becomes its own Nx workspace at `~/Projects/agent-office`, with a GitHub repository of its own. The office is a tool for working on a repository, not part of the product in it, and it was tied to that repository's release, dependencies and rules. Keeping it as one more app in the monorepo lost because every workspace that wanted the office would have to copy it.

**Generic, with the config in the workspace.** The office's code assumes nothing about any one repository; each workspace describes itself in `.claude/office/office.yml`. The workspace owns its departments, agents and rooms, so the file that maps them changes in the same pull request as they do. A config kept in this repository lost because it would drift from the workspace it describes, and per-workspace forks of the office lost for the same reason the monorepo did.

**History kept.** The code moves with its git history through `git filter-repo`, renaming the paths on the way, so `git log` and `git blame` still explain each line. A fresh start lost because the reasons behind the code live in its commit messages. `git subtree split` lost because it takes one path, and the office spans four that also moved files between each other.

**The hook ships as a Claude Code plugin.** The activity hook leaves the workspace's `.claude/hooks` and becomes a plugin from this repository's marketplace, so a workspace enables it with one settings entry and gets its updates with the office. Copying the hook into each workspace lost because the copies would drift from the activity route they post to; having the office write the hook into a workspace's settings lost because the office should never change a workspace on its own.

**Nx and Yarn, like the source monorepo.** The same tools and commands keep the code's configs, scripts and habits working unchanged, and the root config files can be copied and trimmed instead of designed anew. Another package manager or a plain setup without Nx lost because they would turn the move into a rewrite.

**Its own environment and data.** The office has its own `.env` and keeps its chat and session history in its own data, today the database `agent-office.db` at the workspace's root, ignored by git, instead of in the workspace's tracked files. A separate app reading a workspace's secrets, or writing into its checkout, would break both the separation and a later deployment on a server. The root account's variables are renamed to `OFFICE_ROOT_*`, since they no longer borrow another app's.

**Writers are configured, not coded.** Which agents may change the workspace, where and with which programs is a `writers` entry in `office.yml`. The rules hardcoded for the HR role today belong to one workspace's way of working.

**The old docs stay behind.** The office's docs pages and handoffs in the source monorepo describe it as part of that repository; they are read as source material and rewritten here instead of being filtered across.

**Ports stay at 3010 for the page and 3510 for the service**, so existing bookmarks, launch configs and the hook's default address keep working.

## 2026-12-03: branches

**`develop` for development, `master` for production.** Work lands on `develop` through pull requests, and `master` holds what runs in production, as in the source monorepo. A single `main` lost because the office keeps the source monorepo's habits, and its tooling and rules already assume these two branches.

## 2026-12-03: one branch

**A single `master`.** This replaces the `develop` and `master` decision above. Work lands on `master` through pull requests from short branches. There is one developer and no environment besides the founder's machine, so a `develop` branch would only be merged into `master` again with nothing in between. `master` was kept over `main` to match the source monorepo's name for its production branch. Committing straight to `master` lost because a pull request keeps a reviewable diff for each change.

## 2026-12-03: ports and one process

**Ports 3000 for the page and 3500 for the service.** This replaces the decision above to keep 3010 and 3510. Those ports were chosen to fit beside the source monorepo's other apps; on its own the office takes the plain ones.

**Built, the office runs as one process.** The service serves the page's build as static files on port 3500, beside its API, so running the office is starting one process on one port. The page already calls the API by relative paths, so nothing in it changes. Development keeps the page's Vite dev server on port 3000, proxying to the service, for hot reload. Running Vite inside the service in development too lost because it ties the page's dev server to the service's restarts for no gain while one person works on it.

## 2026-12-03: no root account

**GitHub is the only sign-in, and the first person in is the superadmin.** The root account with its email and password is gone, and so is its desk: the founders' room starts empty and each person gets a desk when they first enter. The first person ever to sign in becomes the office's superadmin, kept in the office's database. A prompt typed into a Claude Code session outside the office carries no sign-in, so it is said from that session's own desk. A password account lost because it is one more secret to set and share, and GitHub already decides who belongs to the organization. Letting anyone in on loopback when no GitHub App is set lost because the office should need the same sign-in wherever it runs. A small setup step in the page, for the GitHub host (for GitHub Enterprise), the App's client ID and secret and the rest sign-in needs, is planned so the App need not be set by hand.

## 2026-12-03: an app people install

**One SQLite database.** The office keeps everything it stores in `agent-office.db`, a SQLite database, through Node's built-in `node:sqlite`, instead of files in a data folder: the superadmin, the chat history, the saved session ids, the images and its own settings. A normal app keeps its data in one place that migrates with it. A folder of JSON files lost because it has no migrations and grows a format per file. `better-sqlite3` lost because it is a compiled add-on that needs prebuilt binaries or a C++ toolchain on every machine, and gains only Node 20, which ends in April 2026.

**A setup command, then one command to start.** `agent-office setup` asks once, in the terminal, for the workspace, the GitHub host, the GitHub App's client ID and secret, and how the agents sign in to Claude, and keeps the answers in the database. `agent-office` then starts the office and opens it in the default browser, and `agent-office --desktop` opens it in a desktop app. `agent-office` is a placeholder name. A setup screen in the page lost because the office has nobody signed in to ask until GitHub sign-in already works.

**It carries its own Node.** The `agent-office` command is a Node single executable application built with Node 26, so whoever runs it needs no Node of their own, and `node:sqlite` is always there. Node 18 could never run the office: Vite needs 20.19 and Vitest 22.12.

**A Tauri desktop app.** The desktop app is a Tauri window that runs the same `agent-office` executable as its sidecar. Electron lost because it ships its own Chromium and Node with every app, while Tauri uses the system's web view and the office already brings its own Node in the sidecar.

## 2026-12-03: the office runs inside its workspace

**The workspace is where the office is started.** `agent-office` finds its workspace the way git finds a repository: the nearest folder at or above the one it is started in that holds `.claude/office/office.yml`. `OFFICE_WORKSPACE` is gone. A workspace installs the office's packages and runs `yarn agent-office` in itself, so the office is a tool the workspace uses rather than a separate app pointed at it. A path in the office's settings lost because it ties one office checkout to one workspace and has to be kept right by hand. The office still reads only its own `.env`, until `agent-office setup` keeps its settings.

## 2026-12-03: settings come from the workspace

**The office reads the workspace's `.env`.** This replaces the office's own `.env` from "its own environment and data" above: since the office runs inside its workspace, whoever runs it sets its settings there, `OFFICE_API_URL`, `OFFICE_URL` and the GitHub App's, and the environment overrides them. The ports are theirs to choose; the office only defaults to 3500. The plugin's hook finds the office the same way, from `OFFICE_API_URL` in the environment or the workspace's `.env`, so one setting moves both, and `AGENT_OFFICE_API_URL` is gone. `agent-office setup` will keep these settings in the database later.

## 2026-12-03: one address, under the office's own name

**`AGENT_OFFICE_URL` is the office's one address.** It replaces `OFFICE_URL` and `OFFICE_API_URL`: the office runs there, serves the page there and has GitHub send people back there, and the plugin's hook reports there. The ports stay the choice of whoever runs the office, by this one setting. A workspace's `OFFICE_URL` or `OFFICE_API_URL`, left from an office that lived in it before, no longer means anything to this one. Two addresses lost because the built office serves its page itself, so a second address only ever pointed somewhere nothing ran.

## 2026-12-03: rooms, departments and agents edited from the page

**A room holds departments, and an agent names its department.** `office.yml` lists the rooms, each with its departments, and an empty room is allowed; each agent file names its `department` in its frontmatter, and that gives it its desk. The departments folder of roles and the `<department>-<role>` file names that seated agents are gone, and so is the `departments` setting. The office's agents are its agent files, not every agent Claude Code knows, so its own agents and plugins' no longer fill the lobby. Rooms holding agents directly lost because the department heads and their reviews in [the product](05-product.md) need departments. Keeping folders of roles lost because the page would have to create folders and names for something one key in the agent's file says.

**The office reads the workspace again when it changes it.** The floor plan is read from the agent files and `office.yml` when the office starts and whenever the page changes them, and every open page gets the new plan in a `floor-plan.changed` event, with no restart. That event is never replayed: a page that connects gets the plan as it is at that moment, after the replay, so nothing older can stay on it.

**Claude shapes an agent in a chat.** A person starts a new agent by saying what they want, not by picking a room: Claude drafts the whole agent, its room and department included, an existing one or a new one. The draft opens in the agent form, with a chat beside it where they ask Claude for changes, for a saved agent too; each answer fills the form again, and whatever they typed into the form goes to Claude with their next message. The office asks Claude through the Agent SDK's structured output, with no tools, none of the workspace's settings and no saved session, and nothing is saved until they save the form, which creates the new room or department first. This stands in for HR and the office's templates in [the product](05-product.md#agents) until they are built.

## 2026-12-03: each person pays with their own Claude credential

**Agent work runs on the credential of the person it is for.** Every person adds their own Claude credential after signing in: an API key, a subscription token, or both. Whoever starts a turn, creates a job or sends a waiting request pays for it, and someone without a credential is blocked rather than spending anyone else's. The owner's credential from setup is the owner's alone, never a default for others. Credentials are encrypted with a key from their owner's passkey or password and unlocked only while a job runs. [The product](05-product.md#each-persons-own-claude-credential) has the rules in full, and what is still open before building.

## 2026-12-03: HR is the office's starting agent

**The office ships HR, and setup writes it into the workspace.** HR's agent file lives in this repository, in `apps/server/starting-agents`, and setup writes it into the workspace's agents folder, leaving an agent file of the same name that is already there as it is. From then on the copy is the workspace's own: it sits at a desk by its department like any other agent, and the page edits it like any other. HR doesn't write files; it opens its drafts in the founders' editor with the office's `propose_agent` tool, and they save them from the page. A built-in HR the office runs from its own copy lost because Claude Code only knows agents from the workspace's files, and a team can't adapt an agent it can't edit.

## 2026-12-27: an agent's port is set for it

**`PORT` is set to the first of an agent's own ports, for every command it runs.** Claude Code asks a person before a command that sets a variable in front, such as `PORT=4000 npm start`, and in unattended work nobody answers. In the runs with two projects agents could not start the app on their own port, and features were parked for it. The variables a project's `app.start` sets in front are taken off and set the same way. Allowing such commands lost: it would loosen a check to get what the office can simply give.

## 2026-12-27: the office ships a coordinator, and nobody it ships has a fixed look

**The coordinator's role is an agent file like any other.** Setup writes it beside HR's, named by `coordinator.agent`, so a workspace has a coordinator that knows its job from the first start and a team can change it. An office home gets the master coordinator's role instead: it talks with the owner and passes each instruction to the coordinator of the repository it is for. How a coordinator talks and what the office doesn't let it do stay in the office, since they hold everywhere.

**`office.yml` goes before the file.** A workspace that names `coordinator.instructions` or `coordinator.person` has described its coordinator already, so setup writes none there. Where both are given, what `office.yml` says wins, field by field.

**A shipped agent's person is generated.** The files say nothing about it. The gender, a name that fits it and is common where the company is, and the look are drawn from the company's name and the agent's id, so two offices don't have the same people, no role always has the same gender, and one office offers the same person each time, unless somebody there has the name already. It is written into the agent file when the agent is saved, and is the workspace's own from then on. A look drawn anew by chance each time lost because a template would change its face whenever the list is opened.

## 2026-12-03: a new agent is hired through a pull request

**Saving a new agent opens a pull request instead of writing its file.** HR writes the branch name, commit message, pull request and announcement to the workspace's own rules; the office commits the agent's file and its room in a worktree of its own, branched from the remote's default branch, pushes it and opens the pull request with no further question, since saving was the founders' approval. The checkout is never touched: the agent is seated as being hired, with the pull request's link, until its file is in the workspace, and leaves if the pull request is closed unmerged. Until each agent has its own GitHub App, the push and the pull request use this machine's GitHub CLI login. Changing or removing a saved agent, and editing rooms, still write the workspace's files directly. HR running git herself lost because each command would need an approval the office can't ask for yet, and a model gets git wrong more often than the office does.

## 2026-12-03: a department has a head, and only the CEO creates one

**Departments stay, because each has a head.** Today a department only decides where its agents sit, which agents naming their room would also do; it is kept for what hangs on it in [the product](05-product.md#people-and-roles): its head, the head's review of changes to its agents, and later its rules. Only the CEO creates a department and sets or changes its head, by hand or by asking HR, who proposes it in the editor for the CEO to save. A department gets rules of its own, one markdown file, only once several of its agents must share them; until then an agent's rules live in its own file and the workspace's `CLAUDE.md` and rules. Recreating the source monorepo's folder per department lost because one agent per department doesn't need it, and making each room a department lost because a room holds several.

## 2026-12-03: settings live in the database, never in the workspace's `.env`

**`agent-office setup` saves the settings, and the office reads nothing else.** This replaces "settings come from the workspace" above. Setup asks for the office's address, the GitHub host, the GitHub App's client ID and secret, which it checks with GitHub first, and the agents' Claude sign-in, and saves them in `agent-office.db`. The office no longer loads the workspace's `.env`: that file is the workspace's own, and a workspace with a GitHub App or a Claude token of its own would collide with the office's under the same names. For a server deployment an environment variable overrides a saved setting, but only under the office's own prefix, such as `AGENT_OFFICE_GITHUB_CLIENT_ID`. The plugin's hook reads the saved address from the database. Reading both the `.env` and the database lost because two places for one setting drift apart.

## 2026-12-04: setup builds the office, and its files stay in `.claude/office`

**`agent-office setup` starts a workspace from nothing.** Run where no `office.yml` exists, it offers to make the workspace at the root of the git checkout it runs in, else of the Node monorepo, else in the folder itself, writes a starting `office.yml` naming the GitHub organization, and enables the office's plugin in the workspace's checked-in `.claude/settings.json`. A workspace no longer has to be prepared by hand.

**The office's workspace files stay in `.claude/office`.** `office.yml` sits there with the coordinator's and the assistant's files it points at, beside Claude Code's own `.claude/agents` and settings, since the office lives only through Claude Code sessions. A root `agent-office.yml` lost: easier to spot, but it would split the config from the files it names and add to a root that belongs to the workspace's own project, and setup now writes the file, so nobody has to find where it goes.

## 2026-12-04: the office installs as an npm package

**People install the office from its npm package, not as a single executable.** This replaces "it carries its own Node" from "an app people install" above, and the desktop app's sidecar with it: the desktop app starts the installed office instead. The Claude Agent SDK runs every agent session as a Claude Code process, using a Claude Code binary of its own, about 380 MB per platform, that npm installs with it as a dependency. A package brings it the way it brings any dependency, so a machine needs only Node 26. It is `@agent-office/cli`, providing the `agent-office` command, since the unscoped `agent-office` on npm is another project's. It is installed locally, not globally: people run `npm create agent-office` in the workspace, which runs the `create-agent-office` wrapper and through it `@agent-office/cli`'s setup, setup adds the office as a dev dependency with the workspace's package manager, along with `agent-office` and `agent-office:setup` scripts, and `npx agent-office` then runs the version pinned there, the same for everyone who clones the workspace. A single executable lost: it would either carry that binary inside and unpack it on first run, making every download about 450 MB per platform, or require Claude Code installed apart from the office.

## 2026-12-04: the server moves to Rust

**The server is rewritten in Rust, and runs without Node.** This replaces the NestJS server and "a machine needs only Node 26" from the npm package above. The office becomes one small native executable, `agent-office`, holding the server, setup and the hook; the page stays React and three.js, built into it. The server uses axum, laid out as close to Nest as Rust allows: each Nest module becomes a Rust module with its own router and its services, services are structs handed to the routes through axum's state, guards become extractors, the zod request schemas become serde types checked the same way, and the event stream stays SSE. It answers the same API, so the page and `@agent-office/api` don't change.

**The office drives Claude Code through a Rust client of its own.** Anthropic publishes the Agent SDK for TypeScript and Python only, and the Rust crates named after it are other people's. The client speaks Claude Code's stream-json protocol over the process's stdin and stdout, the protocol the SDK speaks, with the SDK's installed source as its reference: the prompts streamed in, tool approvals, the office's own MCP tools, hooks, resuming a session and the usage request. Running the TypeScript SDK inside the executable through QuickJS, with AWS's LLRT modules standing in for Node, lost: it loads, but LLRT's child process differs from Node's where the SDK depends on it, so every SDK release could break it in ways only a run shows.

**Claude Code is downloaded on its own, not through npm.** The office pins a Claude Code version, downloads that version's binary for the platform from `downloads.claude.ai/claude-code-releases` the first time it needs it, checks it against the release manifest's SHA-256 and keeps it once per machine, the way Claude Code's own installer does.

**npm still delivers the office.** `@agent-office/cli` carries the executable for each platform in a package of its own, the way esbuild and Nx ship theirs, so `npm create agent-office`, the local install and the scripts stay as step 13 made them; Node is needed to install it through npm, not to run it.

**Setup draws its questions with ratatui.** It is the Rust library Nx draws its terminal with, on crossterm, and replaces the plan to use Clack; clap reads the command's arguments.

## 2026-12-24: the plugin is a package of its own

**The plugin is released with the office, at the office's version.** This answers the open question about the plugin's versions. Setup writes the version into the workspace's settings and moves it when a newer office's setup runs, so the hook always fits the office it reports to. It is `@agent-office/plugin` rather than a folder in `@agent-office/cli`, because Claude Code downloads a plugin's whole package and the hook is a few lines of shell. The marketplace is written out in the workspace's settings, since Claude Code fails to load a marketplace of the type `npm`. Following a repository's default branch lost because the hook could then change under an office that doesn't know it yet.

## 2026-12-24: the office keeps nothing running that has no work

**An idle office is one small process.** A Claude Code process takes about 60 MB while it waits and 160 MB while it answers, and the office runs all day beside the work it is for. So the coordinator's and each agent's process ends after two minutes without work and is resumed by the next message, which costs that message the second or so Claude Code takes to start. The office itself runs in the background without the package manager that started it. Keeping every session open lost because it spends memory on agents nobody is talking to; ending each one right after its answer lost because a conversation would then pay the start on every message.

## 2026-12-24: the hook shows the office a key

**The office takes activity only with a key it writes for its hook.** The route took any report made on this machine, so any program there could put words in the chat, in a founder's or an agent's name. The office now draws a key at each start and writes it beside its address in the person's home, where only they can read it, and a report speaks for its own session alone. A key saved by setup lost because every person who clones the workspace would need it, while the hook already looks for the open office. It doesn't stop a program run by that same person, who could read the key; nothing the office can store would.

**The hook runs no program the workspace names.** The run folder held the path of the executable the hook runs, so a repository that brought such a file chose the program. The run folder now holds a random name, and the executable is read from the file of that name in the person's home. Checking that git doesn't track the file lost because an archive has no git.

## 2026-12-25: an agent has a backup model

**The office changes to the backup model itself.** The best model for a job may be one the plan only covers with paid credits or limits by the week, and an agent working unattended must not stop there. Claude Code's `--fallback-model` steps in when a model is overloaded or gone, and the office passes it, but at a limit it only prints that the limit is reached. The office then sets the running session to the backup model and tells it to carry on, so nothing said in the conversation is lost. Starting another session lost because it loses the unfinished turn, and telling one kind of limit from another because trying the backup model once costs nothing when the whole plan is used up.

**The office passes an agent's effort to its session.** Claude Code reads `effort` from an agent's file only when it runs as a subagent; as a session's main thread, the agent would think at the default. The key is still Claude Code's own, and `backup-model` is the office's, since Claude Code has none for one agent.

## 2026-12-25: a new agent can start from a template

**The office ships a template for each common role of a company.** Business roles such as analysis, marketing, sales, support, finance and legal are there beside the engineering ones, because work that is only right as code isn't finished. A template is a whole agent, with its department, person, models, effort, tools and instructions, and opens in the agent form, where a person changes it and saves it as any new agent. The templates are agent files in `apps/server/agent-templates/roles`, built into the executable. What every role shares, such as naming sources, deciding instead of asking, and leaving publishing and payments to the founders, is written once in `every-role.md` and added to each. Writing them all into the workspace at setup, as HR is, lost because a team would start with twenty agents it hasn't chosen.

## 2026-12-25: everyone may hire an agent, only the superadmin changes one

**Anyone signed in creates agents; changing and removing them is the superadmin's.** Everyone sees the rooms and agents, starts an agent from a template, from Claude's draft or by hand, and hires it, because a hire is only a pull request that somebody reviews and merges before the agent joins. Changing or removing an agent, and everything about rooms, writes to the workspace at once with no review, so it stays with the superadmin, and so does creating an agent's file without a pull request. A new agent that HR proposes opens for everyone until somebody hires it, and a change HR proposes opens for the superadmin only. The office checks this itself; the page only hides what a person can't do.

## 2026-12-25: the agents the office ships fit the company's country

**Templates are written with variables, which the office fills in for each company.** A name, a currency or a weekend that is right in one country is wrong in the next, so a template and HR's file say `{{name}}`, `{{company}}`, `{{country}}`, `{{market}}`, `{{language}}`, `{{currency}}`, `{{time-zone}}` and `{{weekend}}` instead. The office takes the country from the time zone of the computer it runs on, which needs no question and no request to anybody, and a workspace whose team sits elsewhere says so under `company` in `office.yml`. Where nothing tells the country, as on a server in UTC, the text stays neutral and the names international. An agent is filled in when a person opens the template, so its file in the workspace holds plain text that they can read and change. Asking for the country at setup lost, because the computer nearly always knows it.

The countries' languages, currencies and weekends come from the Unicode CLDR 49.1, their time zones from the tz database, and both are built into the executable. The first names are the office's own list, one for each part of the world.

## 2026-12-25: the office studies the company it works for

**The company brief is a file in the workspace.** An agent that knows only the code builds what is right as code and wrong for the business, so the office writes down who the customers are, how money is earned, which rules hold and what comes next, and every session reads it. In the workspace it is reviewed, corrected and kept like any other document, and it stays when the office goes. The office's database lost because no person and no session outside the office would see it there.

**A study is three sessions, and none of them has both the workspace and the web.** The first reads the workspace and names what to look up, the second looks it up and sees nothing but those topics, and the third reads the workspace again and writes the brief with what was found. A web page can hold text that tells Claude what to do, and a session that could read private files and also fetch an address could be talked into sending one there. What still leaves the workspace is the list of topics, which the first session is told to fill only with what the company says in public. One session with every tool lost for that reason, although it would be shorter.

**What can't be found is asked once, and nothing waits for the answer.** The study puts every question for the founders in one list with the guess the office goes by meanwhile, so agents working unattended don't stop to ask. Statements carry their source, because a guess that reads like a fact would steer a whole night's work.

## 2026-12-26: the office works by itself

The owner's specification for a self-running office and their later messages on Discord settled what the office does; these are the choices made on the way. [The office's own work](06-own-work.md) describes the result.

**It is part of the Rust service, with its state in SQLite.** Features, tasks, threads, ideas and notes are rows of the office's database, and the work is a loop that looks at them, so a killed office goes on where it was. A separate worker process and a job queue lost because they are a second thing to run, and the office must stay small.

**Each agent works in a clone without a remote, and only the office pushes.** "No agent can merge to master" then holds by construction, not by a prompt: an agent has nothing to push with. Git worktrees of the checkout lost because they share its config, hooks and stash with the person who works there.

**Rights are enforced outside the agents.** A builder's write to the tester's tests is refused by Claude Code's sandbox for commands and by the office for its file tools, and a branch that changes them anyway goes back to the builder before anyone reviews it. The tester gets the feature's description and the app, and nothing of the builder's reasoning.

**The usage comes from Claude Code's own stream.** A real `rate_limit_event` was captured and is a test fixture. Readings older than ten minutes count as unknown, and with an unknown usage nothing starts.

**Screenshots lie on a branch of their own.** `agent-office/evidence` holds what the release pull request shows, and no code. GitHub has no API for a picture in a pull request's text, and committing them beside the code would put them into the release.

**A project without alpha isn't released unless `release-without-alpha` allows it**, and the release then says that only the local test was done.

**Conflicts between the specification and this repository.** The specification names `docs/decisions.md`; decisions stay in this file, where they were. It names projects and a task platform; this repository names no workspace, so both are settings. It ends with a pull request to `master`; the repository has no remote, so its text is kept [as a file](release-self-running-office.md), and [what is blocked](blocked.md) says so. It lets the office write to the project's repository; [the contract](02-workspace-contract.md#what-stays-out-of-the-workspace) said "in three ways only", which now speaks of the checkout.

## 2026-12-26: one calm voice to the owner

**A queue in the code decides when the owner hears something.** Everything for the owner is a note with a kind, and the kind alone says whether it goes out at once, with the hourly news or after the quiet hours. A prompt that asks for restraint lost because one eager session would break it.

**The coordinator takes one message per turn, and only the owner's turns may change the work.** Other people who are signed in talk with the same coordinator in the office. Its tools for features and rules work only while it answers the owner. What others said stays in its context, so a person could still try to talk it into something for the owner's next turn; everyone who can sign in is a member of the organization, and the tools can't merge, release or delete.

**Status, pause and the like need no model.** They are read as fixed phrases in English, Russian and Azerbaijani and answered from the database, so they work at the limit.

**Replies are in simple English**, as the owner asked, whichever language they write in.

**The owner is told of an outage by the office itself.** It looks at a page the project names. That works only while the office runs, so it is a help and no replacement for a monitor elsewhere.

**The coordinator decides instead of asking back.** “Happy to, but I need your OK” bored the owner, who then had to ask twice (2026-12-29). So a reply opens with what happens, and where a wish could go two ways the coordinator takes the one that can be undone, such as archiving instead of deleting, and says which. What only the owner may do stays theirs.

## 2026-12-26: Discord is the office's second screen

**Discord only, without a layer for other messengers.** The owner dropped Telegram, and an interface with one implementation would only be in the way.

**The office's chat holds the conversation, and Discord mirrors it.** Each message is kept once under the id it has where it was written, so nothing is doubled or echoed, and the chat goes on while Discord is away. Making Discord the source lost because the office would then be silent without it.

**One bot.** The coordinator's bot writes with the owner alone, and also makes the channels and roles and shows the threads. There used to be a second, silent one for the server, so that the token in the conversation couldn't change the server; the owner wants a single one, which is one application and one token to set up. No bot command changes the server, and an office that has two goes on with the coordinator's. Agents speak through a webhook, each under its own name; they have no pictures there, since Discord would load those from a public address the office doesn't have.

**The Discord settings are saved by `agent-office setup`, not in `.env`.** The specification wanted environment variables; the owner decided otherwise. The office's database is git-ignored and only its user can read it, as the GitHub App's secret already is. A workspace may also have a `DISCORD_BOT_TOKEN` of another bot, which the office must never use.

**No privileged intent is asked for.** A bot that asks for *Message Content* without being granted it isn't connected at all. The office connects without it and reads messages again over the API, which holds their text once the owner turns the intent on in the developer portal; until then it sees direct messages and those that tag the bot.

**One thread per feature, and one open question per task.** A thread per task lost because the agents of a feature need the same talk. Sessions that only answer in a thread can't change files. An owner's word that ends with a question mark asks something and settles nothing. What the owner writes in a thread without tagging anyone also reaches the coordinator, which answers in the project's channel. A thread deleted in Discord stays deleted there and goes on in the office.

**Ideas are decided with buttons that work once.** The first version used the owner's 👍 and 👎; they could be pressed twice, taken back and mixed up, and the owner asked for buttons. A click while the office is offline is lost, and Discord tells the person so. An idea rejected without a word is remembered as rejected, but gets no line in the brain until a comment gives a reason, since a guessed reason would steer later work. There is no round that asks agents for ideas; they hand them in while they work, which costs nothing extra.

**Pictures go both ways, up to four a message and about 4 MB each**, as in the office's chat. Others are named as something the coordinator can't open. Pictures from threads and ideas reach only the coordinator.

## 2026-12-27: What the first live features changed

**A command Claude Code can't check stays refused, and the agent is told how to say it plainly.** The sandbox holds agents' commands in, yet Claude Code still asks a person about some, such as one that writes to a path in a variable. The office could have allowed those, since the sandbox would probably hold them too; that would weaken a check for no more than comfort. The refusal now gives the reason and says that other commands run, because agents took it for a ban on all of them.

**What the talk finds missing becomes a task, and only the coordinator hands it out.** Those who answer in a thread may only read, so a gap they agreed on was released as it was. The coordinator knows what was asked for, and one who hands out keeps the same gap from being built twice. The feature passes its test only once these tasks are done. After five of them the rest goes into the release as a risk, so talk can't keep a feature open for ever.

**Agents' commits name no tool.** Claude Code's own line about itself is turned off for them; how commits are written is the project's to say.

## 2026-12-27: What the first feature in a real project changed

**Nothing is merged on reading alone.** In that project no check could run, and the reviewer approved the change after reading it. A review now says what kept the checks from running, and such an approval counts for nothing: another look first, since one agent may miss the way, then the owner, who alone can put the setup right. Merging with a risk noted in the release was the other choice, but then a broken setup would let everything through.

**The office tells Yarn and Node of the sandbox's proxy.** Claude Code names it in variables neither reads by itself, so no package could be installed. A settings file above the clones does it for Yarn without a change to the project, and a variable for Node. Letting commands out of the sandbox would have been simpler and is what the sandbox is there to prevent.

**Yarn leaves out the files the sandbox refuses, as npm does.** Some packages ship settings of an editor or an agent, such as `.idea`, which Claude Code's sandbox never lets a command write, wherever they are. npm warns and goes on; Yarn stops the whole install. A small plugin beside the settings file above the clones has Yarn go on too and say how many files it left out. It covers only those names and only inside `node_modules`; every other refusal still stops the install, and the sandbox is as strict as before. Installing outside the sandbox lost, because a package's scripts would run there.

**Rust's crates have a cache of the office's own too.** Cargo keeps them in the owner's home, where an agent can't write, so a crate that wasn't on the machine yet couldn't be added. Agents don't read the owner's crates.io token either.

**`~/.yarnrc.yml` stays readable, and the docs warn of it.** It can hold a token, but Yarn stops when it may not read the file, so hiding it would stop every project that uses Yarn.

**A project may name harmless variables in `office.yml`.** Some projects can't even be built without a few addresses. Reading them from the project's `.env` would have handed agents its secrets.

**Colleagues in a thread see the work they talk about.** They looked at what was merged, took a finished branch for lost and ordered it again. They now look into the task's own clone and are told how far each task is. A task made of a gap also waits for the work under way, since only then is it clear whether anything is missing.

## 2026-12-27: A repository can move into an office home

**`--multirepo` moves the folder's content, not the folder.** The home keeps the repository's path, so an editor, a terminal or a script that opens it still finds something there. Making the home next to the repository would have left two folders, and which one is the project's would have been a question.

**A journal undoes a migration, not a copy.** Each change is written down before it is made and undone in reverse. A copy of the repository would have needed its size again, and putting it back would have changed the files' times and broken what holds them open. Undoing works after a crash as well, since the journal is on the disk.

**The office opening is a part of the migration.** A home whose office can't start, for example because its port is taken, is worse than no home, so that puts everything back too.

**No is the choice the question opens with.** Pressing Enter without reading then changes nothing.

**Editor folders don't make a folder full.** An editor writes `.idea` or `.vscode` as soon as an empty folder is opened in it.

**A project without a remote waits.** Git can't add a submodule without an address, and a made-up one would break every clone of the home. The next start after a commit of the project is on its remote adds it. The home writes down the last commit the remote has, not the checked-out one, which may be only on this machine.

## 2026-12-27: Several projects work at once

**One office, one limit, a queue for each project.** The project the owner wrote about last goes first, but never twice in a row while another has work, so no project starves. One the owner puts first stays there until they say otherwise. There is no "last": holding a project says the same more clearly.

**A held project finishes its save, not its task.** Its running agents write their handoffs and stop, and its talk waits. The owner's word on an idea and a release that was already merged still count, since those are the owner's own. When the whole office resumes, a held project stays on hold, and the coordinator says so.

**From 80 % no run starts at all.** The next step of a task counts as new too; letting begun tasks run through all their steps would have passed 85 % on the way. The smaller office from 70 % on stays.

**A project's work never pushes another's out.** When one project has all the places, another's waits until a run ends. Stopping an agent for it would cost what the agent has read.

**Every run ends with a handoff, and none goes on with an old session.** A long session costs more with every turn and is lost with its machine; a note and git aren't. Handoffs are kept for each role of a task, because a reviewer who reads the builder's words judges the words. A run is told to save after thirty minutes, and after forty such runs on one step the owner is asked.

**The summary of ten handoffs is checked in code.** The run that writes it has no tools, and one that names no failed attempt although the handoffs do is refused. Without failures in it, the next agent would try them all again.

**`worktrees` means clones.** A git worktree writes into the `.git` of the repository it comes from, which every agent could then change. The name stays, since it is what people know. `off` gives a project one agent at a time.

**A merged task's folder goes only when nothing in it can be lost.** Anything uncommitted, or a commit the remote doesn't have, keeps it, and the task's thread says so.

**Ports are handed out, not enforced.** Claude Code's sandbox has no limit for them. Each agent gets ten of its own, and `{port}` in `office.yml` puts them where the project needs them.

**An agent can't even read another project.** Its file tools are held to its own folder, and the sandbox hides the other projects and their agents' folders from its commands. The account's connectors are kept out of these sessions as well: they reach far beyond the repository, and each session paid for reading what they offer.

**What an agent may not read it may not write either.** The first real run showed why: Claude Code's sandbox always lets commands write in its own temporary folder, and a project that lay in there got a line from another project's agent, although reading it was refused.

**In an office home a project works in the repository of its name.** Before, one without a `directory` worked in the main repository without a word, and two projects pushed into one remote. Two that would still share a repository are refused at the start.

**A feature with nothing to press passes on being looked at.** The tester must have opened it in the browser and say what was there. A click was asked for before, so a text on a page or an address that answers could never pass.

**A project's part of the usage is counted in what its runs cost.** The plan's percentages don't say who used them, and tokens weigh differently from model to model. Claude Code's own amount for each run weighs them already. It is shown as a part of the whole, not as money, since a plan isn't paid by the run.

## 2026-12-27: The office can be opened in the local network

**The office's address may be this machine's own in the local network.** The owner wants to open the office from a phone. The office still has one address: with `http://192.168.1.20:3500` saved it listens there and on `localhost`, and GitHub sends people back there. It isn't on by default, and nothing about who may enter changes: everyone signs in with GitHub and must be in the organization. Listening on every address (`0.0.0.0`) lost, because the office would then answer in any network the machine joins, and an address that names no single host can't be checked against a request.

**Only an address of a private network counts, never a name or a public address.** The office starts agents that change code, so it must not be put on the internet by a typing mistake. A request has to name that exact address, which keeps out a site that rebinds its own domain, and a page has to come from it. The hooks report over `localhost` only, because prompts and replies don't belong on the network.

**It stays plain HTTP, so it is for a network one trusts.** Whoever can read the network's traffic could take over a sign-in. A certificate for a private address would have to be installed on every device. A VPN with encryption of its own is the way to use the office from elsewhere.

## 2026-12-27: An office home describes the office, its repositories describe themselves

**A home's `office.yml` is about the office alone.** The owner's words: it "must contain office info and under the office repos can be different orgs", and "each repo must have own office.yml too". So a home holds its name, its owner, the coordinator who talks with the owner, and the list of its repositories. How a repository is worked on stays in its own `.claude/office/office.yml`, the same file as in single mode. One file for everything lost: it would mix what differs from repository to repository, and a repository couldn't be used alone any more.

**A home has one owner, who alone signs in.** One organization can't speak for repositories of several, and letting in the members of any of them would show each the others' work. More people can be let in later; taking access away again is harder. The owner is named by their GitHub login, so the GitHub App needs no permission and no installation. A list of people lost at the owner's word.

**A warning names its subject.** An agent picks what a release warns of from four subjects, signing in, payments, stored data and permissions, and says what changes there; the office adds what the changed files' names tell, Markdown left out. Warnings in the agents' free words lost: "no stored data is touched" made the release ask for a backup, and an owner who sees false warnings stops reading them. What a builder couldn't check goes to the reviewer and what is still open then to the tester, so the release names only what the last test left open.

**A home has two levels of coordinators.** The master coordinator talks with the owner. An instruction goes to the coordinator of the repository it is for, who plans it and gives each task to one of that repository's agents. This uses the queue and the plan every project already has, so limits, handoffs and turns hold for it as they are; a conversation in which coordinators pass work along by talking lost, because it would be gone after a restart and nothing would hold it to the limits. A coordinator belongs to one repository, and the master to the office, whatever the repositories are. With fewer than two of them there is nothing to stand above, so the repository's coordinator takes the master's place, in a home as in a workspace of its own; a home that lists no repository yet, or whose only one can't be read, is answered for by the home's own.

**The master can ask, and asking changes nothing.** The repository's coordinator answers from a session in its own repository, which may only read there and remembers the talk. A wish has to go in as an instruction, so that nothing is built outside the queue.

**The coordinator can't give a task to everybody.** It chooses among agents that may change files, without HR, itself, and whoever reviews or tests in that repository. So nobody judges their own work, and an agent meant only to read doesn't get to write.

**A mistake in one repository's file doesn't stop the others.** That repository is left out and the coordinator says why when it comes up. Refusing to start lost, since one repository failing must never stop the rest.

**A home that a migration made still has its project's settings in its own file.** It works as before, with one coordinator and the repository's people in the office. The migration writes the new shape once the page shows each repository's own people; before that, a migrated office would lose its rooms.

## Open questions

- **Visibility and the marketplace.** Whether the GitHub repository is private, and if so how each workspace's sessions authenticate to install the plugin from it.
- **Where tasks live.** Which tracker holds this project's tasks, and whether it keeps a work record (job notes and handoffs) the way the source monorepo does.
- **The server.** Running the office behind the team's VPN with a checkout of its own: where, how it is deployed, and who may reach it.
- **One GitHub App per agent.** How the office holds each agent's GitHub App credentials and commits through GitHub's API under that agent's name.
- **The people's desks.** Whether the "founders" desks for the people who sign in become a configurable name and room in `office.yml`.
- **The licence.** The packages are public on npm but marked `UNLICENSED`, which gives nobody the right to use them.
- **The command's name.** `agent-office` is a placeholder for the command; the package is `@agent-office/cli`.
- **Signing and updates.** How the desktop app and the executable are signed for macOS and Windows, and how they update.
- **The API contract.** Whether `@agent-office/api` ever gets published for clients outside this repository, or stays internal.

## 2026-12-28: What the first evening on a phone changed

**With a token, the limits are read from Claude's answers.** A sign-in by token may not ask for the plan's usage, so the page said that limits don't apply, and the office forgot what the agents' answers had told it and wouldn't have paused at 80% and 85%. Each answer comes with both windows, so the office keeps the newest one, and has Claude say one word when none is recent. A token whose answer brings no numbers counts as unknown, and nothing new starts, never as a plan without limits.

**A touch screen selects no text but the chat's.** A double tap selected the whole picture of the office. Text can still be selected in the chat and in fields, and everywhere with a mouse but in the picture.

**The page writes times and numbers as the device's language does, in English texts.** Clock, weekday, percent, thousands and dollars follow the phone. Translations can come later without touching this, and the page still says it is English, so a browser offers a right translation.

**HR and the coordinator are system agents.** The office can't work without them, so the page marks them and offers no way to remove them, and the server refuses it. Both can be changed like any agent.

**An agent file is read the way Claude Code reads it.** A description such as `What people see: pages, texts` isn't valid YAML without quotes, but Claude Code takes it, so many agent files have one. The office left such an agent out, and a coordinator never gave it a task.

**The first sign-in says who the owner of a home is.** Setup asked for a GitHub username, which can be mistyped, and then nobody gets in. Now it asks for the App's client ID and secret and has the owner sign in at once, which also shows that the callback address is right before anything is saved. Making the first person who enters the running office its owner lost: on a local network that could be anybody who is faster. Setup's link holds a secret only the terminal shows.

## 2026-12-28: The Discord server has one channel per project

**Each project has a channel, and there is no channel for tasks.** The owner didn't like `tasks` and couldn't tell which project a direct message was about. In a project's channel the place says it. Categories with several channels per project lost, because most of them would stay empty.

**A task is one message that is kept up to date, and the agents' talk is in its thread.** The talk is there for whoever opens it and in nobody's way. When the answer to the owner already stands in the project's channel, it becomes that message, so nothing is said twice.

**One `ideas` forum for all projects.** Forum tags filter by project, and the owner has one place to decide. A forum holds twenty tags, so from the nineteenth project on, ideas have no project tag; the log says so.

**Only what needs the owner tags them.** Everything else in the channels is silent, also the answers to what they wrote a moment ago, since they are looking at the channel then.

**A gone project's channel is moved, never deleted.** Discord has no archive for channels, so it is a category of that name. While a repository of the home can't be read, nothing is moved, since nobody knows then which projects are gone. The former `tasks` channel is left where it is; the office no longer writes there, and the owner may delete it.

## 2026-12-28: What two projects and a real one at once changed

**Agents run Nx without its helper processes.** They talk over Unix sockets, which the sandbox refuses, and Nx then gives up when the clone's path is too long for a socket, so no check of an Nx project could run. Letting sockets through in a folder of their own worked too, but opens the sandbox further for no more than a little speed. The graph and every task come out the same.

## 2026-12-28: Every repository has its own company brief

**A home's brief moved into its repositories.** One text for all of them told a second product's planner about the first one's customers, prices and plans. A repository without a brief is planned with none, because nothing misleads less than another product's. The three sessions of a study read that one repository and its history.

**Git sees a brief, in a home as in a single repository.** It belongs to its repository, and a team or another computer gets it only through git. The office first hid a home's briefs in `.git/info/exclude`, because a repository may be public; the owner decided against that on 2026-12-29. The office doesn't commit a brief by itself: that stays the owner's step.

**Studies queue up, one at a time.** Several at once would use up the plan for the agents' work. Studying many waits while the usage is over the limit for new work, as tasks do. A single study starts at once, since a person just asked for it and is waiting.

## 2026-12-29: The chat is for the coordinators

**The chat lists people, coordinators first.** It listed conversations, so an agent nobody had written to was missing, and the Claude Code sessions outside the office, which nobody can write to there, filled it. Now every coordinator and agent has a place from the start, and sessions are seen at their desks alone.

**A repository's coordinator can be written to, and the master answers.** The owner talks with the master alone, so the message goes there, marked with its repository. Letting each coordinator take the owner's tasks itself lost, because two of them could promise things that contradict each other. A field that refuses to write lost too: nobody reads why.

**One person talks with the owner, however many repositories there are.** With one repository the home's coordinator does both jobs: the repository's, by that repository's own instructions, and the master's. A second repository takes the first job away and leaves the second, and each repository then has a coordinator of its own. So the owner never meets a stranger because a repository was added. Drawing the only repository's own coordinator lost at the owner's word (2026-12-29): the person they knew would have shrunk to one repository's coordinator, with somebody new above them. A home that describes nobody borrows the person of its only repository.

**Who talks with the owner may read the whole home, but not its secrets.** The only repository's coordinator works in the repository, so Claude Code asked a person before every look at the home's `office.yml`, and the office answers such questions with no. Now the home is open to them as it is to a master. `.state`, which holds the office's tokens, and `.env` files are closed to both, which a master could read until then.

**Whoever writes or works is shown working.** The coordinator plans and answers at one desk, and the end of an answer used to clear the planning too. So a desk keeps the office's own work by its id and is idle only when nothing is left. A turn of a coordinator counts from its first word, and so does a colleague's word in a feature's thread. The row of names in the chat has a dot beside whoever is at work.

## 2026-12-29: A model out of credits doesn't stop the office

**A refusal for missing usage credits counts for its model alone.** Some models are paid for with credits beside the plan. Claude Code reports that one of them is refused until the credits start anew, which can be weeks away, in the same event as a plan's limit. The office took it for the plan's and stopped everything, although the step had already gone on with its backup model. The plan's own windows, or a refusal of the backup model too, still pause the office.

## 2026-12-29: The owner sets how much of the plan the office may use

**Settings have a page of their own.** It opens over the whole screen at `/settings`, from its icon in the corner, and the office closes meanwhile. A panel beside the office lost at the owner's word: settings will grow, and a phone has no room for both.

**Each of the plan's windows has its own stop, for a while or for good.** The owner wanted 90 % “for a week or for a month in both 5h and 1w separately”. A chosen stop holds until the next day, the next Monday or the first of the next month begins in the company's time zone, for 24 hours, 7 or 30 days, or until it is changed, and then the one from `office.yml` counts again without anybody thinking of it. The smaller team before the stop and the pause after it keep their distance, so there is one number to choose. Changing `office.yml` instead lost: it needs a restart, and a stop meant for a week would stay. “For a day” alone lost too: it meant 24 hours, and the owner took it for the rest of the day.

**A stop can be chosen from 75 to 100 %.** The owner set the range. The slider still shows the whole limit from 0 to 100 %, as the bar above it does, and its handle stops at 75 %. The pause stays at 98 % at most, since agents need room to save their work, except at 100 %: there the owner has chosen to use the plan up. An agent that Claude refuses then stops with its work kept, and one whose answers begin to be paid for beyond the plan changes to its backup model or stops. Only the superadmin chooses, since it is their plan; everyone signed in sees it.

**On a phone the status bar spans the screen and holds the panels' icons.** The owner called the short bar with a column of icons below it ugly and full of empty space. The bar and its icons stay in place while its card grows to 60 % of the page and shows the open panel, which scrolls inside. Another icon swipes to its panel with one tap, always as if it were the next one, so no panel passes in between. A finger swipes between the panels too: they follow it without React, and it doesn't take over up and down scrolling or a wide table's own scrolling. A panel over the bar lost: the icon jumped to its corner, the others vanished, and changing panels took two taps. Settings and signing out are icons in the corner at the bottom left on every screen, beside the chat or above it.

**A sign-in belongs to the browser, not to one tab.** The page kept it for its tab alone, so opening the office in a new tab, or a phone putting the old one away, asked for GitHub again, which looked like a restart signing everyone out. The office itself keeps sign-ins in its database, where a restart leaves them alone. Now every tab shares one, and signing out in one signs out the others. It still ends after 12 hours.

**A panel costs a phone little, however much is in it.** A tap on an icon redrew the whole 3D office with its shadows and worked out the company brief and every chat message again, which lagged on a phone. Now the office, the chat and each panel are drawn again only when something of their own changes. The brief, often more than 50 KB, scrolls virtually with `@tanstack/react-virtual`: only the pieces on the screen and next to it are on the page, and it looks exactly as the whole text did. For that it is formatted first and only the result is cut, since cutting the text itself changed its lists and spaces, and every piece is measured out of sight before it is scrolled to. Its cost is that the browser's own search finds only the pieces on the page, and that a change to the spaces in `MARKDOWN_COMPONENTS` belongs in `BLOCK_MARGINS` too.

## 2026-12-30: The office updates itself

**The owner's merge is the yes to an update.** The owner wants the office to develop, ship and upgrade itself. It already builds, tests and hands over a release; until now a person built the merged version and restarted it. Now it does that part too, and only from the branch the owner merges to. Letting the office merge its own release lost: that merge is what keeps an agent from changing the program that holds all agents' limits.

**The home's `office.yml` names the build, not the project's.** The build runs outside the sandbox. Were its command in the project's repository, a change there would decide what runs on the owner's machine before anybody reads the new version.

**The old version is the one that swaps.** An office can't start its successor after it ended, and a new version might not run at all. So the version known to work ends the office, tries the new one and comes back when that fails. Swapping the program's file and restarting lost, because nothing would be left to notice that it doesn't open.

**The database comes back only when its layout changed.** Its copy is seconds old, but what the owner wrote in those seconds would be gone. The version before can read the database as long as its layout is the same.

## 2026-12-30: A repository brings all its agents into the office

**Every agent of a connected repository gets a desk and a chat, not only its coordinator.** The owner connected a repository with fourteen agents and saw one. A home reads each repository's agent files and rooms as that repository's own office would, the moment it is connected.

**They go by `shop:reviewer`.** Repositories may have agents of the same name, and one id for both would mix up their desks and chats. A hyphen, as in `shop-coordinator`, lost, because `shop-web` with `editor` and `shop` with `web-editor` would be one.

**They sit in rooms of their repository.** Sharing the home's rooms lost: two repositories' `engineering` would become one room that says of nobody whose they are.

**The office looks at the files every ten seconds.** This replaces reading them only at the start and after a change from the page: a pull or an editor changes them too, and the owner wants no restart. Watching the folders lost, because it needs another library and one watch per folder, and reading some twenty small files costs next to nothing.

## 2026-12-31: A request holds what the task needs

**The cost of the office's work is mostly its conversations, sent again on every turn.** The owner wants each request to use fewer tokens. Of what 45 real runs used, more than half was that. The first message alone had up to 95,000 characters: every decision ever made, the whole talk, and the same feedback once for each time the task was stopped.

**What grows with every feature is cut, and what holds for the task stays whole.** The task, its acceptance points, the rules, what was sent back and the owner's words are never shortened. Older decisions and older talk stay one search or one call away, and the text says so. Sending a summary of them lost, because nobody could tell what it left out.

**A conversation is summed up at about 120,000 tokens.** That is where Claude Code begins when its window is set to 150,000. Replayed on the same runs, 100,000 saved no more, since every summary costs too and has the agent look things up again. A summary can lose a detail of the task, so the agent reads its brief again after one, word for word. A smaller limit for a command's output lost as well: Claude Code then shows the first 2,000 characters and the agent reads the rest in another turn.

**A budget of tokens for a task lost.** The owner said no to one: an agent finishes its task.

**All rules are in `.claude/rules`, and most load only with the files they are about.** The owner asked for it. `CLAUDE.md` sent every agent through all the docs, 187,000 characters, and was itself sent with every request. Now it says what the repository is, three short rules hold everywhere, and the others name their files under `paths`. A rule for a part of the code names the section of the docs that explains it. The rules for NestJS, Drizzle, Zod, React Native and environment variables are gone, because nothing here uses them any more, and Rust has its own.

**A project's own rules are put in order when the office first loads it.** The owner asked for it, and for no rule to be trimmed. One project sent 52,000 characters of rules with every request, most of them about tools the request didn't touch. The agent that learns the project reads all its rules anyway, so it also answers where each belongs, and the office's code moves the text. An agent that rewrites the files itself lost: it could change or drop a rule, and nobody would see it among so many words.

**Agents read the office's log through a tool, not as a file.** The owner asked that the coordinator and the whole office have it, after the coordinator could only guess at a failure the log named. `read_log` gives the newest warnings and errors, takes a search, hides what looks like a secret, and shows the company's time. The office's own agents get all of it. A project's agents don't get what names another project or its tasks, since an agent sees only its own project and may write what it read into a public pull request. Opening `.state` to them lost, because the database and the keys are there too. An agent file whose `tools` or `disallowedTools` leave the tool out still counts when somebody writes to that agent directly: the limit is the project's own.

**The log outlives a restart.** The office wrote it anew at every start, so an update by itself took away the trace of what failed before it. Now each start writes on, and a log over 1 MB is put aside as `office.old.log`, of which there is one.

**Whoever works on the office knows of the others from `docs`.** The owner asked that the office and a Claude Code session think in parallel, and that tasks pass between them and to subagents without anybody carrying news. Each open piece of work is one short file in `docs/work`, so two never change the same one. A page of its own beside the docs lost, because the agents in their clones can't read it, and so did one page for all open work, because parallel changes would clash there every time.

**An office home gets one rule of its own, and no copy of its projects' rules.** The owner asked for it. The rule names the places by pattern, so it holds for a repository connected later without a change. Copying the rules into the home lost: the copies would grow old, and every conversation would carry the rules of every project.

**Projects are prepared at once, not at their first task.** The owner asked for it, also for projects the office had known for long. It is a job of its own beside the features, so it holds up only a task that would have to learn the same project. It shows in a window of its own and not in a panel: on a phone a swipe in a panel already leads to the next panel, and here it leads to the next project. The icon goes once everything is ready, since nobody needs it again.

## 2026-12-29: An office marks its Discord server

**The mark is one line at the end of the `general` channel's topic.** It says “Used by the office “name” (id).”, where the id is a short random code the office makes once and keeps in its database, since two offices can share a name. What the owner wrote in the topic stays. When the whole would be longer than Discord's 1024 characters, the owner's part is cut, never the mark. A pinned message lost, because it needs the pin permission, and so did a role or a channel of its own, which change the server's layout.

**An office is called by its home's name.** That is the name in the home's `office.yml`. An office in a workspace of its own goes by its only project's name, or by its folder's name when it has several projects.

**The bot reads who uses the server before it does anything else.** It only reads the server and its channels, and tries again while Discord can't be reached or the bot isn't in the server. A server with this office's mark goes on as before. A server with no mark counts as free when this office has a record of it, or when no channel has a topic an office writes; the office then marks it. Another office's mark, or office channels without a mark that this office never recorded, mean another office uses it. The second is called “earlier office”.

**On another office's server, the bot doesn't connect at all.** It makes, changes and posts nothing there and sends no direct messages, and notes for the owner are no longer kept for Discord, so nothing piles up for later. The office's chat asks the owner once for each server and other office, also across restarts, and lists the three answers: “continue here”, “new server” and “not this server”.

**The answers are fixed phrases, read only while the bot keeps off a server.** They are understood in English, Russian and Azerbaijani, in any case and with any signs around them, before any other command. At any other time they go the usual way, so “continue” alone still means resume. The answer is kept in the database by the server's id, with the office it was about, and a later answer takes its place.

**“new server” and “not this server” hold whoever marks the server; “continue here” holds only against the office it was about.** After the first two, the bot stays off without reading the server again, and the owner isn't asked again. A saved “continue here” doesn't count when another office's mark is there, so the owner is asked about that office.

**“continue here” works without a restart.** The answer wakes the waiting bot. It moves the other office's text channels and forums into a category named after that office, made or found by its name. Each one gets a single change that sets its category, and the marked one's topic loses the mark in the same change. Nothing is deleted and no message is touched. The marked channel moves last, so a try that breaks halfway still shows the server as the other office's. Each moved channel is remembered at once and never becomes this office's, even when its name is one the office needs. The office then makes its own `general`, project channels and `ideas` forum beside them, and marks its own `general`. When Discord refuses a move, the owner hears once what Discord said, and the bot tries again by itself, and at once when the owner answers again.

**“new server” gives the bot's own invitation link.** The link is made from the bot's id, which the bot reads from Discord, with the same permissions as in setup. The office stays off the server, and a new server's id has no answer kept, so it works as usual.

**One bot token has one running office on this computer.** Before its bot starts, an office takes a lock in the person's home folder, in `~/.agent-office/discord/`. The lock file is named by the SHA-256 of the bot's token, so no file, file name, log line or message holds the token. Beside it, a file only its owner can read names the office and its folder. The lock is held for as long as the office's process lives, and the system releases it however the process ends. A lease kept in Discord lost: it would only catch offices that share a server, which the mark does already, and the owner runs everything on one machine.

**An office that finds the bot taken stays off Discord for that run alone.** Its bot doesn't connect and doesn't try again, and notes for the owner no longer wait for Discord. It writes a warning in its log, and its chat says once which office in which folder uses the bot: stop that office, or give this one another bot with `agent-office setup`, then start it again. Its work and its chat go on. The next start after the other office ended takes the lock and connects. When the lock can't be checked at all, for example because the home folder can't be written, the office stays off Discord for that run too and says why, since two offices on one bot would both answer the owner. Stopping the whole office lost, because its work and chat don't need Discord.

**What the chat says about a taken bot holds for its run alone.** The note can wait through the owner's quiet hours or while the owner is talking, also across a restart. So each start takes back an earlier run's note before it posts anything, and says it again only when the bot is still taken. Taking it back once the lock is held lost: the notes start being posted while the bot starts, so the old note could still go out first, and a start without Discord would never take it back.

## 2026-12-29: The owner can clean the Discord server

**A clean starts only when the owner writes “clean the server”.** It is a fixed phrase in English, Russian and Azerbaijani, read without a model like `status` and `pause`, so it works at the plan's limits too, in the office's chat and in any of the office's Discord channels. Cleaning by itself lost, once per server or on every start: the office is meant for any company, and it would move the channels of a server people already use, while the owner's own channels are promised never to move by themselves. Leaving the wording to the coordinator's model lost too. So a new server or a new office is never cleaned without the phrase, and channels added later stay until it is written again. The wish is kept in the database until the owner has heard what changed, so a restart doesn't lose it, and the phrase written again meanwhile starts no second clean. While Discord isn't connected in the run, or the bot keeps off the server until the owner answers about it, the owner hears why and nothing is kept.

**A wish is for one server, and for no project.** It names the server the office was on when the owner wrote the phrase, and it is carried out on no other. When the office is on another server by then, or the bot finds that another office uses this one, the wish is put away, and the owner hears once, where they asked, that the server wasn't cleaned, or what the clean changed before it stopped, and may write the phrase again. A wish without a server lost, because it would clean a server nobody asked about after `agent-office setup`. The phrase is also read only in a message that names no project and no feature's number: “shop: clean up the server” stays a task for the shop, and “clean the shop server” and “clean the server #3” go to the coordinator, since they most likely mean something else than the office's Discord server.

**What holds nothing is deleted, and the rest moves.** A channel of any kind that never had a message or a post is deleted. Every other channel the office doesn't use moves into the category “archive” with its messages and its own permissions, so nothing that holds data is deleted and every move can be undone. A category left empty is deleted, and so is an “archive” that ends up empty; one the clean made itself and deleted again isn't named. What Discord refuses is skipped and the rest goes on, so a full category, which holds at most 50 channels, refuses only the moves beyond that. Afterwards the owner gets one message where they wrote the phrase: what was deleted, what moved and which roles went, each by name, and what Discord refused, with Discord's reason. While Discord can't be reached or slows the bot down, the bot tries again by itself and tells the owner once. Each change is kept beside the wish as soon as it is made, so that one message names all of it, whether Discord stopped a try or the office itself did with a restart. Keeping it only when a try ends lost, because an office that stops in the middle of a try would forget what that try deleted. A clean that Discord doesn't let finish says why, and still names what it changed until then.

**What the office uses always stays.** That is its `general`, every project's channel, also one put away in “archive”, the `ideas` forum and “archive” itself. The channels of another office that were moved out of the way stay with their category, since they were put aside on purpose, and so do the server's community rules and updates channels, which Discord needs. Any category that holds one of them stays too, such as Discord's “Text Channels” around `general`.

**A role goes only when the office made it for a colleague who is no longer there, and it has no rights.** Discord doesn't say who made a role, so the office goes by its shape: no rights, no colour, not shown apart, mentionable, not managed, named like a colleague's role, and no colleague of today has that name. The roles on record, the owner's own roles and any role with rights stay. While a repository of the home can't be read, nobody knows who is called what, and no role is deleted.

**A role on record that is still named for who had it before is renamed.** A role on record is its colleague's role of today, whoever it was first made for. A start finds it by its id and leaves its name alone, so after the person behind a colleague changed it still says “Sam (Builder)”. The clean gives it the name of today with one change that sends only the name, and the owner's message names the old and the new name beside the roles that went. Only a name with that role's own title counts, alone or after a colleague's name, because the office itself never calls the role anything else. Any other name, such as “The planner”, or “Sam (Reviewer)” on the builder's role, is one the owner gave it, and stays. Renaming every role whose name differs lost: the owner may rename everything, and each clean would undo it. Rights the owner gave such a role play no part, since a new name changes none of them. A rename Discord refuses is skipped and told with Discord's reason, and while a repository of the home can't be read, no role is renamed either.

**Threads and messages aren't touched.** Discord tucks idle threads away by itself, and the owner asked about the server. Nothing on the office's page changes apart from the chat's replies.

## 2026-12-31: A repository can leave an office home

**Its folder is moved aside, never deleted.** It goes to the home's `.state/disconnected/<name>`, which the home's git ignores, and a second one of the same name goes to `<name>-2`. The folder can hold unsaved work, `.env` files and the repository's own database, and deleting data is the owner's alone. Deleting `repos/<name>` lost, and so did leaving it in `repos/` untracked, where the office would keep seeing it.

**The kept folder is a whole repository.** For a submodule that git cloned itself, the history is in the home's `.git/modules/<name>` and the folder holds only a file that points there. That git folder moves in as the folder's `.git`, so `git status` and `git log` work in the kept folder with nothing else. Leaving the history in the home lost: the kept folder would stop working, and the home would hold a repository it no longer has. A repository that holds its own `.git` folder is moved as it is, with any submodules it has. A layout that wouldn't work after the move is refused before anything changes, not guessed at, and [the architecture](01-architecture.md#an-office-home) names each one.

**Every step can be taken back.** The steps write to [the migration's journal](01-architecture.md#an-office-home), as the move into a home does. A failure puts back `office.yml`, the submodule and the folder as they were.

**The home's commit is made only when nothing else is staged.** `chore: disconnect <name>` would take the owner's staged files along under the office's words. The office's changes then stay staged, and the owner commits them with their own. When nothing at all is staged, there is no commit either. That happens when the repository's connect was never committed, so taking it out leaves the home as its last commit has it, and git refuses a commit of nothing. A commit that changes nothing lost.

## 2027-01-01: A repository leaves while the office runs

**The owner says yes on the page first, and nothing changes before that.** A repository leaves through a request that only the superadmin sees and answers, the way a new one comes in. It names the repository, its GitHub address, its unfinished features, its agents at work and the folder it will be kept in. Taking it out as soon as its name is given lost: agents would be stopped in the middle of their work for a name that may be mistyped.

**The chat only asks.** The coordinator who talks with the owner has one tool for this, `disconnect_repository`. It makes the request and changes nothing itself, so no agent can take a repository out. It is refused unless the owner was the last to write to the coordinator, as the tool that connects a repository is. A message is heard as [the command](06-own-work.md#talking-with-the-owner) only when it says nothing else: `remove shop` alone may be any wish, and after `disconnect` without a name the coordinator asks which one. Hearing the wish in any sentence lost: a task that speaks of removing something would open a window instead of being built.

**Its agents save first, and the owner can call it off until they have.** After the yes nothing new starts in the repository, and its agents at work are told to save, as on the owner's pause. The folder is moved only when none of them is at work, so no agent writes into a folder while it moves. Stopping them at once lost: what they hadn't saved would be left in a folder the office no longer reads. Until the last of them has stopped, the owner can call it off, and the repository goes on as if nothing was asked. Once the folder is being moved it is too late, and the office answers that instead of stopping halfway. The hold is kept in memory alone and is not the owner's pause: an office that stops while agents save has changed nothing on disk, so after its next start the repository goes on.

**The coordinator's answer is waited for before the folder's programs are ended.** Every program whose working folder is in the repository's folder is ended before the folder moves, and with one repository in the home the coordinator who talks with the owner works there. So once the agents have stopped, the office waits for the answer that is under way, five minutes at most, as it does before [an update](06-own-work.md#its-own-updates), and the owner can still call it off meanwhile. Ending the programs at once lost: the owner's yes would cut off the very answer that tells them the window is open.

**The folder is moved aside, and the owner is told where.** It goes to `.state/disconnected/<name>` through [the steps on disk](01-architecture.md#an-office-home) and is never deleted. The chat names the place, says that the folder is a whole repository with its unsaved changes and `.env` files, and that the owner deletes it when they no longer need it. The office gets no way to delete it, since deleting data is the owner's alone.

**The records stay.** The repository's features, tasks and chats stay in the database, and so do its agents' work folders and everything on GitHub. Its unfinished tasks are neither cancelled nor parked. The work loop leaves out the tasks of a project the office no longer has, so they rest as they were, and the status reply no longer names them. Cancelling them lost, because it would say of work that it was given up when only the repository left. Parking them lost too: a parked task waits for the owner, who took the repository out on purpose. What becomes of them when the repository is connected again isn't decided here.

**The repository a home was made from can't leave, and neither can the repository of an office without a home.** The projects and settings of the `multirepo: main` repository are in the home's own `office.yml`, so taking it out would mean turning that file into another kind of office. An office that lives inside its one repository has nowhere to move it, and the service that takes repositories out isn't made there at all. Both are refused with the reason, and nothing is asked.

**One repository changes at a time, coming in or leaving.** Both kinds of request are kept in one place, so the office never changes two repositories at once and the page never asks two things. While one is under way, the next is told to wait. While one waits for the owner, the next is told to answer it first. An update of the office waits for one that is under way, because a restart would break it off.

**A try that failed stays until the owner answers it.** Everything is put back, the repository's work goes on, and the request shows the problem. Yes tries again, and no closes it. Dropping the request with the failure lost, because the owner would have to ask again to learn what went wrong.

**Once the journal is ended, the disconnect is done whatever comes after.** Nothing can be put back then: the folder is moved, and `office.yml` and the submodule are changed. What fails afterwards is written to the office's log: the home's commit, or reading the rooms and agents a second time to show them. The owner is told where the folder is kept all the same, and the request ends as after any other disconnect. The pages drop the repository's rooms and agents at the office's next look at its files that can read them. Showing the failure on the request lost: “Try again” would be offered for a repository that is already out, and the owner would never learn where its folder went.

**The agents still at work are one number on the request.** It is counted when the owner is asked and again and again while the agents save. A second number inside the waiting state lost: the request would hold the same fact twice, under one name.

**Whoever talks with the owner afterwards goes on in the same conversation.** With one repository left its coordinator talks with the owner again, and with none left the home's own coordinator does. The conversation is given to the folder they work in now. It is found by the path of the folder it was held in, not by the folder, which may be out of the office by then. A new conversation lost: the owner would lose what was said before, in the very answer that tells them where the folder went.

**Discord needs nothing of its own.** Showing the home without the repository wakes the server's keeper, which moves the channel of a project the office no longer has into “archive”, with its messages. A step of its own for the channel lost, since it would do the same thing a second way.

## 2027-01-02: An office home keeps hearing its owner with no repository left

**The office's own work is there in every home whose `office.yml` has `office` or `repos`.** Before, it ran only while the office had a project. Once the last repository was out, the owner's messages went to the coordinator's session as anybody's would, so its tools refused the owner's next disconnect or connect as if somebody else had written last. Now the owner's messages, the work loop, Discord, and the tools that connect and disconnect a repository are there in such a home also with no repository, and after a start with none. Keeping the check on projects lost: a home that lost its last repository could never get one back, not even after a restart.

**A home fresh from `--multirepo` keeps what it had.** Its `office.yml` has `multirepo: main` and neither key, and it always has its main project, so this change leaves it as it was. Telling a home by its folders instead lost, because it would also change that home, which has nothing to do with the last repository leaving.

## 2027-01-02: A failed disconnect says its problem in plain words

**The window says what couldn't be done in the owner's words, and leaves the system's words to the log.** Before, a folder that couldn't be moved showed what the system said, as it was: the full path of the home and “Permission denied (os error 13)”. Now a folder that can't be kept names both places from the home and says why, going by the kind of error. Another move running in the home says to try again in a moment. Every other problem with a file, `office.yml` or git says that the office's log tells why, and the log has the whole error. When putting everything back stops too, the window says so, and why is in the log as well. Rewording the migration journal's own message lost, because the home's migration in the terminal uses it too, and there the full path helps the person who ran it.

## 2027-01-02: A chosen stop can end with its window

**“Until the next reset” is the first choice, “Until I change it” the second.** The owner asked for both, and for each window apart. So the five-hour stop ends at the five-hour window's own reset and the weekly one at its own, and then the usual stop counts again. The end is fixed once the reset is known, so a later window never makes the choice last longer.

**A reset nobody knows yet is waited for.** Claude names none while a window isn't in use. Refusing the choice then lost, since the owner can't know when the office last heard of the plan. The stop holds, the page says that it waits for the reset, and the first reading that names one sets the end.

**A stop has three steps, 5 % apart.** The owner's rule: 5 % below it the office takes no new jobs, at it the office stops but not by force, and 5 % above it agents are paused by force. Before, a begun task waited at the stop half done just like a new one; now it has 5 % to be finished in. The rule holds for a stop of 100 % and in the hours of full use too, so new jobs end at 95 % there. Starting them up to the end lost, because Claude would cut them off right after they began.

**A job is a task, not a feature.** A feature can take longer than a window lasts, so counting one that was begun as a single job would let the office go on with new tasks up to the stop.
