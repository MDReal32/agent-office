# The office's own work

The office can work on projects by itself: the owner writes one line, and it plans, builds, reviews, tests and hands over one release pull request. The owner is the superadmin, the first person who signed in. This page describes how that goes; what a project sets is in [the workspace contract](02-workspace-contract.md#the-offices-own-work), why it is this way in [the decisions](04-decisions.md#2026-12-26-the-office-works-by-itself), and what it can't do yet in [what is blocked](blocked.md). Without a project under `work` in `office.yml`, none of this runs, except in an [office home](01-architecture.md#an-office-home) whose `office.yml` has `office` or `repos`. There it runs also with no repository left, so the owner talks with the home's coordinator as before, and a repository connected later is worked on without a restart.

## From one line to a release

1. **Plan.** The coordinator reads the project brain and the code, and splits the feature into tasks. They are kept in the office's database and, when the project names one, in its task platform too.
2. **Build.** A builder does one task in a clone of its own, on a branch of its own, and checks its work against every rule of the brain. The office pushes the branch and opens an internal pull request.
3. **Review.** Another session, which didn't write the code, approves it or sends it back with reasons. The office merges what is approved into the integration branch, but nothing whose checks couldn't run: a reviewer who only read the code looks again, and if there is no way to run them the task is parked and the owner hears what the setup lacks.
4. **Test.** The tester uses the app in a browser as a person would, first on this machine, then on alpha, and there on a phone too when the project has a mobile app. Running the existing tests doesn't count: a pass by a tester who never used the app is sent back. For a feature with nothing to press, type or choose, such as a text on a page, the tester opens it in the browser and says what was there. Each bug becomes a new task and each case worth keeping an end-to-end test.
5. **Release.** The commit that passed every test goes to the branch `agent-office/release`, and one pull request to the base branch holds everything that passed so far. It is written for somebody who doesn't read code.
6. **Report.** At `release-time` the owner gets the pull request's link, or hears that nothing is ready and why.

Only the owner merges to the base branch. The office has no command and no tool for that, nor for releasing to production, deleting data, spending money or giving permissions.

### Who may write what

| Agent                 | Writes                                                                     | Reaches                                        |
| --------------------- | -------------------------------------------------------------------------- | ---------------------------------------------- |
| Coordinator, reviewer | Nothing that is kept                                                       | The project's `domains`                        |
| Builder               | Its clone, but not `qa-tests`, the brain, `.github` or Claude Code's setup | The project's `domains`                        |
| Tester                | Only `qa-tests`, in its clone                                              | The project's `domains`, its app and its alpha |

Agents work in clones without a remote under `~/.agent-office`, never in a checkout a person uses. Their commands run in Claude Code's sandbox, which hides the checkouts people use, with their `.env` files, and the keys in the home folder from them, and the office checks every file they write with its own tools too. Only the office pushes.

An agent works in its own project only. The work folders of the office's other projects, and those of other offices on the machine, are hidden from its commands, and the office refuses its file tools every path outside its clone. In an office home the rest of the home, such as `office.yml`, stays readable for its commands, but its secrets don't.

The sandbox lets commands out only through a proxy. The office has Yarn and Node use it, which pass it by otherwise. Yarn's settings in the home folder, `~/.yarnrc.yml`, can't be hidden, because Yarn stops when it may not read them: keep no token in there, but name a variable, as in `npmAuthToken: "${NPM_TOKEN:-}"`.

### When something fails

A task that failed three times gets one last try by a fresh agent that knows nothing of the others. When that fails too, it is parked with its reason and the others go on. A tester may send a feature back six times. The office's own part, such as a push while the machine is offline, is tried twelve times with growing pauses.

A restart loses nothing: features, tasks, sessions, threads and notes are in the database, and what an interrupted agent wrote is committed to its branch before the task goes on.

## Its own updates

An office that works on itself becomes what it built, when [its `office.yml` says how](02-workspace-contract.md#what-the-workspace-holds). The owner's merge of the release pull request is the only yes it needs:

1. Every two minutes it asks the remote what the base branch holds. A version that runs already holds that commit does nothing.
2. It builds the commit in a clone of its own, with low priority, while it goes on working. The new program must say that it is of that commit.
3. It waits for the coordinator to finish an answer, and for a repository that is being connected or [taken out](01-architecture.md#an-office-home). An agent at work isn't waited for: it goes on from its branch after any restart.
4. The version that runs starts itself once more as a helper, which stops the office, copies its database, opens the new version and watches it for ten seconds.
5. If the new version doesn't open or stay open, the helper opens the one before again. The database's copy comes back only when the new version changed its layout.
6. The office that is open then tells the owner, with the features the version brings.

A build that fails is tried three times, ten minutes apart, and a version that didn't open isn't tried again; the next merge is a new chance. `agent-office --version` names the commit it was built from, `~/.agent-office/agent-office` links to the newest version that opened, and `update.log` in the run folder holds what the helper did.

## The project brain

One Markdown file in the project's own repository holds its vision, taste, architecture, decisions, rules and lessons. The coordinator writes the first version from the repository and marks guesses as guesses. Later the office adds to it by itself: every decision made without the owner with its reason, every reason a reviewer sent work back for as a rule, and every correction of the owner's as a rule with their mark. Anyone can correct it by hand. The coordinator plans with the whole brain. Everybody else gets all of it but the older decisions, which they search in the file.

### The project's own rules

`CLAUDE.md` and every file of `.claude/rules` without `paths` are sent with each request, also when they have nothing to do with it. So the office prepares each project once, one after another and before its first task there: the coordinator reads it, writes its brain when it has none, and puts those rules in order:

- A rules file that is about some files only gets `paths`, and then loads only with them.
- A section of `CLAUDE.md` with a topic of its own becomes a file in `.claude/rules`. What the project is stays in `CLAUDE.md`.
- What holds whatever is changed, such as commits, language, security and approvals, keeps loading every time.

No rule is cut, shortened or said differently. The coordinator only names the files, the sections and the globs, and the office's code moves the text and corrects its links. It leaves alone a rules file that has its own frontmatter, a section a tool such as Nx keeps up to date, one that imports a file or links within the page, and globs that match no file. The change is one commit on the integration branch, so it reaches the owner's branch with the next release. A project the office knew before is prepared too, and keeps its brain. The preparation belongs to the project, so it is the same for a repository with an office of its own and for one in an office home.

While a project isn't ready, the page has a **Setup** icon beside the others. It opens a window with a page for each project, which a finger swipes between, and is gone once all are ready. A preparation that fails is tried three times. After that the project's first task learns the project itself, and the office's next start tries again. Its work waits for the plan's limits like any other. When what a preparation does changes, `PREPARATION_VERSION` goes up, and the office prepares every project anew.

In an office home each project keeps its rules to itself. Setup writes `.claude/rules/projects.md` there, which names `repos/*/CLAUDE.md` and `repos/*/.claude/rules` as the places to look and says that no rule holds in another project. It loads only once an agent opens a file of a project.

## The plan's limits

The office itself keeps to them, in code: it measures the usage and slows down, pauses and goes on without asking any agent. The coordinator hands over every task at once and has no say in this. The fuller of the five-hour and the weekly window decides:

| Fuller window | The office                                            |
| ------------- | ----------------------------------------------------- |
| under 70 %    | works with up to `parallel-agents`                    |
| 70 to 74 %    | works with up to `few-agents`                         |
| 75 to 79 %    | takes no new jobs and only finishes what it began     |
| 80 to 84 %    | starts nothing at all and lets running agents finish  |
| from 85 %     | has running agents save, and stops them after a while |

The stop is the 80 % here: no new jobs from 5 % below it, and a forced pause 5 % above it. A job is a task no agent was given yet, a first look at a project, or a study for a company brief. A task that was begun goes on through its review and fixes, and the owner still gets answers. At the stop itself not even the next step of a begun task starts.

Saving means that an agent commits what it has and leaves a note of what is done, what is next and what failed. After `save-minutes` the office stops it either way and commits the rest itself. What was begun goes on by itself once both windows are under 80 % again, half-done tasks first and then fixes, and new ones follow under 75 %. An unknown usage is never taken as none: nothing starts until there is a fresh reading.

The superadmin can have the office stop earlier or later, in each window apart, on the page's settings at `/settings`: from 75 to 100 %, until that window's next reset, until they change it, until the next day, week or month begins, or for 24 hours, 7 or 30 days. When the reset isn't known yet, the stop holds until the first one the office hears of. The smaller team and the end of new jobs before the stop and the pause after it move along, the pause up to 98 %. At 100 % no new job begins from 95 %, and what was begun goes on until Claude refuses, and an agent cut off by that goes on from its branch after the reset. The stricter window then decides, each by its own numbers. When the time is up, the usual ones count again.

On the same page the superadmin sets hours of full use, such as 00:00 to 09:00, and switches them on or off. In them the office may use 100 % of the five-hour window every day, whatever stop is set for it. They are in the company's time zone and may go over midnight. The weekly window keeps its own stop in them. When they end above the stop that counts then, running agents save and the work waits for the reset; work that waits before them goes on when they begin.

The limits are one for the whole office. What each project took of them is shown as its part of what the office's own work cost in the last seven days, in the amounts Claude Code gives for each run. A run that was cut off before its first answer isn't counted, since Claude Code says nothing of it.

## On the page

The Work panel shows every project of `work`, or one of them, with its open features, their tasks and the ideas that wait for a decision. Each project has one state:

| State             | Meaning                                                            |
| ----------------- | ------------------------------------------------------------------ |
| Working           | An agent is at work in it                                          |
| Paused            | The owner put it, or the whole office, on hold                     |
| Waiting for limit | It has work, and the plan has no room or its usage isn't known yet |
| Waiting           | Its work waits for its turn, an answer or a deployment             |
| Blocked           | Every task it has left waits for the owner                         |
| Idle              | It has nothing to do                                               |

The panel only shows. What is to be done, held or put first is said to the coordinator.

A click on a desk opens its card. While somebody works, it names the model that answers them right now, which is the backup once that has taken over, and else the one they begin with. It also shows the tool they use and what they call it with, whichever tool it is, and the page their browser is at. Passwords, keys and tokens are hidden there, a file's text is told only by its length, and a session outside the office tells no more of a call than what it is for.

## Folders and ports

`worktrees` decides where a project's tasks are worked on:

| Setting | A task works in                                                                 | Agents at once in the project |
| ------- | ------------------------------------------------------------------------------- | ----------------------------- |
| `auto`  | The project's shared folder, or its own while another agent works in the shared | As many as there are places   |
| `on`    | Always its own folder                                                           | As many as there are places   |
| `off`   | Always the shared folder                                                        | One                           |

Despite the name these are clones, not git worktrees: a worktree writes into its repository's `.git`, which would then be open to every agent. After each run the office commits what is in the folder and keeps the commit in its own copy of the repository, so a task goes on where it was, also when another one used the shared folder meanwhile. The shared folder starts fresh for each task, and what git ignores, such as installed packages, is gone then: where installing is slow, choose `on`.

When a task is merged, its own folder is removed, but only if everything in it is committed and on the remote. Otherwise it stays, and the task's thread says so.

Each running agent has ten ports of its own, from 20000 on, which `office.yml` can name with `{port}`. The agent is told to start its servers there. The sandbox can't enforce that, so an app that always takes the same port still works for one agent at a time only.

## Handoffs

Runs are short, and no run goes on with an earlier one's session. Every run that began leaves a handoff: what is done, what is next, and what failed and why. One that ran for `run-minutes` is told to save, and a new run goes on. When an agent was stopped before it left a word, the office writes the handoff and names the commit that holds its work. After forty full runs in a row on one step the task is parked for the owner.

A new run reads what its own role left on the task, and is told to compare it with git first and to believe git. The builder's handoffs go only to the builder: a reviewer and a tester judge the work, not what is said of it.

Ten handoffs become one summary, written by a fresh run that has no tools at all. The office refuses a summary that names no failed attempt although the handoffs do, and the next run then reads the handoffs themselves. They are always kept, and an agent can read them with `read_handoffs` when a summary isn't enough.

## What a request holds

Claude gets the whole conversation again on every turn, so whatever an agent is given at the start is paid for on each of them. The office keeps that small:

| Part                     | What an agent gets                                                                                  |
| ------------------------ | --------------------------------------------------------------------------------------------------- |
| The brain                | All of it but the older decisions, 6,000 characters of the newest ones                              |
| The feature's thread     | The owner's words and the newest 8,000 characters of the others'; later only what is new            |
| Earlier runs             | Each run's note once, and what was sent back once, however often the task was stopped               |
| The conversation         | Summed up by Claude Code at about 120,000 tokens; the agent then reads its brief again, unshortened |
| Claude Code's own extras | Neither its skills nor its instructions for commits; in the office's own work no memory either      |
| Pages of the code        | A line for each page, at most 60, with its summary cut at 200 characters                            |

The agents are also told to search before they read, to do independent things in one turn, and to print only the end of a check. None of it leaves out a check. Whoever starts the office with `CLAUDE_CODE_AUTO_COMPACT_WINDOW` set to another size gets that one.

## Pages of the code

A project keeps short Markdown pages on the parts of its code, in the folder its `code-pages` setting names, `docs/code` unless told. Each page covers one part:

```markdown
# The work loop

Takes a task's next step in its clone and hands it to an agent.

Checked at: 1a2b3c4
Covers: apps/server/src/work/flow, docs/06-own-work.md

## What it does

## Main files and types

## How it is tested

## Watch out
```

The office reads a page's head: the lines after its first line that starts with `# `, up to the next line that starts with `#`. A page without such a title has no head. The summary is the first line of the head that isn't empty and starts with neither `Checked at:` nor `Covers:`. The head's first `Checked at:` line names the commit the page was last checked at, and its first `Covers:` line the files and folders of its part, separated by commas, each with or without backticks. The files a page names are the `Covers` paths that are plain paths, of letters, digits and `-`, `_`, `.`, `/`, `@` and `+` only, and every plain path with a `/` that the page writes in backticks on one line.

At the start of a plan, build, fix or review step the office reads every `*.md` file right in that folder of the step's clone, so a branch's own corrections count. The brief then has a section "Pages of the code": one sentence that says to open only the pages the task needs and that, when a page and the code differ, the code is right and the page gets corrected, and then one line for each page, sorted by path, with its summary. A page without a summary shows its title there. At most 60 pages are listed, and a last line then says how many more are in the folder. A summary is cut at 200 characters. Tester and learning steps get no list. When the folder isn't there or has no `*.md` file, the section is left out.

A page gets a warning on its line when:

- its head has no `Checked at:` line, or the line names nothing;
- that commit isn't 4 to 64 hexadecimal digits, or isn't in the history of the clone's `HEAD`;
- a commit after that one, not a merge, changed a file its `Covers` paths match, and didn't change the page too. Only `Covers` paths inside the project are asked for;
- a file it names is inside the project and missing from the clone. A path of more than one part counts only when the clone has its first part, so that a branch such as `agent-office/integration` isn't taken for a file that is gone;
- it has no summary;
- it can't be read, such as a file that isn't UTF-8.

A warning names at most five files, and how many more there are. When git can't be started, or `git log` fails, that is logged and the page gets no warning for it. A folder that can't be listed is logged and has no pages. None of it stops the step.

## What a builder reads

`agent-office reading`, run in the workspace, shows how much a builder takes in before it changes anything. It reads the transcripts Claude Code keeps of the sessions in the office's clones, in the shared folder and in each task's own folder, also of a folder removed since. A session counts as a builder's run when its first prompt begins with the build brief's opening words, `Your task:`. So runs from before the command are counted too.

Up to the run's first Edit, Write, MultiEdit or NotebookEdit it counts the distinct files Read opened, the calls of Read, Grep, Glob and Bash, and the characters of the first prompt and of every tool's result. It leaves out what subagents did and images. It prints one line for each project and day a run began on, with the number of runs and the medians of those three counts. A run that ended without any change is counted on that line separately and left out of the medians. `--days` says how many days back to look, 30 unless told. A transcript that can't be read is skipped and counted in a closing line.

Claude Code keeps a transcript only for a while and then deletes it, so older runs can't be counted. The command only reads: it writes nothing and prints no file's text. It refuses in one sentence, as the office's other commands do:

- while a folder at or above the one it runs in holds `.agent-office-migration`: a repository is being moved or connected there, or such a move was cut short;
- in an [office home](01-architecture.md#an-office-home), the nearest folder at or above whose `office.yml` has `multirepo` or `office`, when that `office.yml` can't be read, isn't valid YAML or has a wrong setting, lists a repository under `repos` that has no folder `repos/<name>`, names a `multirepo.main` folder that isn't there, or has two projects that would work in the same repository;
- outside an office home, when no folder at or above holds `.claude/office/office.yml`. The file itself isn't read, so a wrong one is no refusal here;
- when Claude Code's configuration folder isn't there: the folder `CLAUDE_CONFIG_DIR` names, or else `.claude` in the home folder;
- when it can't find the folder it runs in or the home folder.

## Talking with the owner

The owner writes in the office's main chat or to the coordinator in [Discord](#discord). It is one conversation: the office keeps the messages, and each side shows what was said on the other, pictures included.

- **`shop: add a wish list`** starts a feature in the project `shop`.
- **`status`**, **`pause`**, **`resume`**, **`cancel #3`**, **`first #3`**, **`last #3`**, **`details`** and **`clean the server`** are answered from the office's own state, without a model, so they work at the limit too. A number names one feature. `clean the server` is about the office's Discord server alone, so it is read only in a message that names no project and no feature.
- **`rule: never …`** or a message that starts with "never" or "always" becomes a rule in the project's brain.
- **`connect shop`** and **`disconnect shop`** ask a repository into an [office home](01-architecture.md#an-office-home) and out of it. In an office home whose `office.yml` has `office` or `repos`, also one with no repository left, a message that says only this, without a picture, goes to the coordinator before everything that waits, also while the plan's limit is used up. A repository is also asked out with `/disconnect shop`, `remove shop from the office`, `отключи shop`, `убери shop из офиса`, `shop-u ofisdən ayır` or `shop-u çıxar`. The coordinator calls its tool `disconnect_repository`, which opens a window on the page that asks the owner whether the repository really leaves. Nothing changes before their yes there, and nothing is deleted after it. The tool is refused unless the owner was the last to write to the coordinator, and when the office [asks nothing](01-architecture.md#an-office-home), the coordinator says why. A message that says more, `disconnect` without a name and `remove shop` alone are read like any other message. So is all of this in an office of one repository, where the coordinator has no such tool and is told to say that its repository can't be disconnected.
- Anything else goes to the coordinator, which answers and may do the same things for the owner.

The office decides when it speaks, in one queue, so no agent and no prompt can flood the owner:

- It waits until the owner has been quiet for ten seconds and answers everything they wrote in one message. Discord shows it typing meanwhile. A long answer is cut, and the rest comes on "details".
- After a task there is one reply with the plan. In Discord, how far the task is gets edited into its message, which makes no sound.
- What isn't urgent is bundled into one message an hour at most, each part of it in its project's channel. Nothing is said about commits, reviews, passed tests or retries.
- A ready release and a question only the owner can answer go out at once, several questions as one numbered list, but not in the quiet hours. That production is down goes out at any hour.
- After a break in the connection there is one summary, not every missed message.

### Production

For a project with `production`, the office looks at its page every minute, also while the work is paused. When it doesn't answer or answers with a server error for `down-after-minutes`, the owner is told once, at any hour, and hears with the next news that it's back. When this computer itself is offline, nothing is said. The office must run for that, so it doesn't replace a monitor on another machine.

## Threads and questions

Each feature has a thread, in Discord under the task's message, that the coordinator, the builder, the reviewer and the tester share. Whoever answers looks into the work it is about, merged or not. They ask, disagree and tag each other there, and whoever asked closes the question with the decision and why, which goes into the brain. What the owner says in a thread is settled.

When the talk shows that the feature lacks something the owner asked for, the coordinator makes a task of it, at most five for one feature. It starts once the work under way is merged, and if that holds what was missing, nothing is built. The feature passes its test only once they are done.

When nobody answers a question for `coordinator-answers-after-minutes`, the coordinator answers it or says that it can't and tags who may. After `owner-asked-after-minutes` more, the owner is asked once, the task waits, and the others go on. The time counts only while the office may speak, so not in the quiet hours, a pause or at the plan's limit.

## Ideas

Agents hand in ideas for the project while they work. An idea is never built before the owner agrees, and one like an earlier one isn't posted. Each is a post in the Discord forum `ideas`, tagged with its project, with two buttons:

- **Build it** makes the feature and its ticket, posts the link, tags the post *Approved* and closes it.
- **No** tags it *Rejected* and closes it.
- **A comment** with a better way gets a new version in the same post. A comment on a rejected idea becomes the reason, which is kept in the brain.

The first click counts and the buttons go away. Only the owner's clicks and comments count. A post that Discord archived by itself is opened again; one the owner closed by hand stays closed. The coordinator takes a yes or a no in the chat too, so ideas also work without Discord.

## Discord

The office uses one bot, an application at [discord.com/developers](https://discord.com/developers/applications). It writes with the owner, and with nobody else. It makes these channels in the server, and an office with one repository gets the same with one project:

| Channel              | For                                                                    |
| -------------------- | ---------------------------------------------------------------------- |
| `general`            | The office itself, its limits, or several projects                     |
| One for each project | Only that project, such as `shop`; each task has one message there     |
| `ideas`              | A forum with one post per idea, tagged with its project to filter them |

- **A task is one message** in its project's channel. The coordinator keeps it up to date, from `◐ Building → testing → ready for you` to `✅ Released`, and the agents talk in the thread under it. A task given in the project's channel gets it as the answer; one given elsewhere is answered there, and its message appears in the project's channel.
- **What the owner writes in a project's channel is for that project**, `pause` and `status` included. A reply to a task's message is about that task. In `general` the coordinator works out the project and says which one it took.
- **Only three things make a sound**, in a new message that tags the owner: a release that is ready, a question only they can answer, and production being down.
- **A direct message to the bot is answered there.** The office also writes there when a channel is missing, so nothing is lost.
- **A project that leaves the office has its channel moved** to the category `archive`, with everything in it, and back when the project returns. A repository the owner [disconnects](01-architecture.md#an-office-home) takes its projects along, so their channels move the same way, once the office has read the home again. The office deletes no channel by itself. One the owner deletes is made again at the next start; until then its messages go to `general`.
- **When the owner writes “clean the server”**, the bot deletes the channels that never had a message or a post, the categories left empty and the roles without rights that are named like a colleague's but belong to nobody in the office now, and moves every other channel the office doesn't use into `archive` with its messages. A colleague's role that is still named for who had it before, such as “Sam (Builder)”, gets the name of today; a name the owner gave it stays. Then it answers where the phrase was written with what it deleted, moved and renamed, by name, and what Discord refused. It cleans only the server the phrase was written for: when the office is on another one by then, or another office turns out to use this one, it cleans nothing more and says so, with what it changed until then.
- **The owner may rename and move everything.** A channel that is there already under the right name is taken as it is, and what was written in it before isn't read.

1. Make the application. On its *Bot* page, turn off *Public Bot*, so nobody else can add it.
2. On the same page, turn on *Message Content Intent*, so the bot can read what the owner writes in the channels, threads and ideas. Without it, Discord shows the bot only direct messages and those that tag it.
3. Run `agent-office setup` and choose Discord. It asks for the owner's user ID, the server's ID and the token, and checks them with Discord. If the bot isn't in the server yet, it prints the link that lets it in with exactly the permissions below.
4. Start the office again. The bot makes what is missing; a second start changes nothing.

The settings are saved in the office's database, which only its user can read and git ignores. They are never read from the environment or a `.env`, shown or logged.

| Permission               | For                                                      |
| ------------------------ | -------------------------------------------------------- |
| View Channels            |                                                          |
| Read Message History     | Finding what came in while the office was away           |
| Send Messages            | Writing in the channels, a new post in `ideas`           |
| Send Messages in Threads | New versions of an idea, answers to comments             |
| Attach Files             | Pictures from the office's chat                          |
| Manage Threads           | Tagging, closing and reopening posts                     |
| Manage Channels          | Making the channels, putting a gone project's away       |
| Manage Roles             | Making the coordinator's, builder's, reviewer's and QA's |
| Manage Webhooks          | Letting each agent speak under its own name              |
| Create Public Threads    | One thread for each feature                              |

It doesn't need *Administrator*. The office works with it and says so in its log, because a leaked token could then do anything in the server.

An office set up with two bots goes on with the coordinator's, which then needs all of these permissions. The other one can be removed from the server.

Discord being away never stops the office: the conversation goes on in its chat, and Discord catches up when it's back.
