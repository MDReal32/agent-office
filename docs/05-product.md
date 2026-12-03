# Product

This page is what the agent office is becoming once [the migration](03-migration-plan.md) is done: a product a company installs to run its own office of Claude Code agents. It lists the features agreed on 2026-12-03, grouped by area, and the questions still open. Each area becomes steps in a plan of its own before it is built; nothing here is built yet unless it says so.

## The app

The office is a command-line tool. `agent-office` starts it and opens it in the default browser, and `agent-office --desktop` opens it in a desktop app instead, whichever the person prefers. `agent-office setup` configures it once. The app keeps everything in one SQLite database, as the end of [the migration plan](03-migration-plan.md#after-the-move-an-app-people-install) describes. It is to be containerizable, built into an image that runs on a server; that, and codespaces in place of an IDE, are to be planned separately later.

## People and roles

The office is run by people with roles, laid out like a company:

| Role                         | Who                                                                                    |
| ---------------------------- | -------------------------------------------------------------------------------------- |
| CEO                          | The company's owner, with every right                                                  |
| CTO and other C-level roles  | Each heads a part of the company and its departments, such as the CTO over engineering |
| Developers and other members | Work in a department, under its head                                                   |

- The first person to sign in gets the top role. It may be the wrong person, for example a CTO who signed in before the CEO was invited, so roles can be changed later, a person's own role included: that person becomes CTO once the CEO joins.
- The CEO and the C-level roles invite people and give them roles: other C-level roles, developers and other members.
- Each C-level role has its own subordinates: departments, their agents and the people in them.
- Only the CEO creates a department and sets its head, or changes either. The CEO may ask HR to do it: HR proposes the department and its head in the editor, and nothing changes until the CEO saves it. Until roles exist, the superadmin stands in for the CEO.
- A person may change another department's agent, for example let the frontend programmer use a new skill, but the change goes to that department's head for review, such as the CTO, before it takes effect.
- Today's "founders" and their room become these people and their roles.

### Each person's own Claude credential

Every person adds their own Claude credential after signing in, and agent work runs on the credential of the person it is for, never on the owner's by default.

1. **Who pays for a turn.** Whoever sends a message pays for the turn it starts, including everything the coordinator and the agents do because of it.
2. **Who pays for work that runs later.** Whoever created a job or sent a waiting request pays each time it runs.
3. **No credential yet.** Until someone adds a credential, their messages to agents are blocked, with a link to add one. Nobody else's credential is spent for them.
4. **How credentials are stored.** Each one is encrypted with a key from its owner's passkey, or from a password as the fallback. The office never shows it back or logs it, and only its owner can replace or remove it. When a job needs it, the office sends the owner a link through Telegram or Discord. They unlock it there with the passkey or password, without opening the office. The office holds it only while the job runs, then forgets it and tells them.
5. **Which credentials.** API keys, subscription tokens from `claude setup-token`, or both. With both, the subscription goes first and the API key takes over when its limits run out; each person can change the order.
6. **The creator's credential is gone.** The job goes to that person's head, up to the CEO, who reassigns it to someone else. It waits until then.
7. **Limits run out.** On a subscription, the job pauses until the 5-hour or weekly reset, then continues by itself. On an API key, it pauses at the person's spending limit and goes to their head, as in 6.

Open before building:

- Whether the installed Agent SDK accepts a different credential for each session.
- Anthropic's terms on using a personal subscription for work other people trigger.
- How a phone reaches the office to unlock a credential, and how well browsers support passkey PRF.
- Unlocking through Telegram or Discord needs the notifications add-on; until then, a job waits on the office page with "waiting for <person> to unlock".

## Agents

- The office ships one agent of its own: HR, who hires, fires and edits the agents' rules. Setup writes HR's agent file into the workspace's agents folder, where it is the workspace's own from then on, seated and edited like any other agent. HR is built in: it can be changed but never removed, and the page's Remove button is disabled for it.
- Its head creates, edits and removes the agents of a department from the page. A new agent starts from one of the office's templates, and an agent, HR, drafts it from the template for its head to review.
- Each agent has its own settings: model, effort, the tools it may use, the folders it may write and a spending limit.
- An agent can be paused without being fired, and tried out on a sample task before it is hired.
- Each agent's definition keeps a history, with diff and rollback; the definitions live in git, so the history comes from its pull requests.
- `office.yml` is edited live from the page, departments and rooms included, desks dragged into place, with no restart.
- Each agent writes to GitHub through a GitHub App of its own, so its commits, pull requests and comments are its own, never the signed-in person's.

## Work

- A task board: a task is given to an agent, its status follows the work, and its pull request is linked.
- A tracker connected to it: GitHub Issues, Jira or ClickUp.
- Scheduled and recurring jobs, such as a nightly dependency check.
- Several agents write at once, each in a git worktree of its own, instead of one writer waiting for a clean checkout.

## Approvals

- A tool call that needs a person's OK is shown to the person who may approve it, with approve and deny, instead of being denied as it is today.
- Rules that approve a kind of call in advance, such as git for HR.
- A stop for every agent at once.

## Visibility

- An audit log: who asked which agent to do what, who approved and changed what, and when.
- Each agent's work live, and a replay of past sessions.
- Search across all history.
- Cost per agent and per task, with budgets that warn; the plan's limits are shown already.
- A proper card for whoever is clicked on the floor plan. Today it is a raw list: a name, a line of room, kind and status, then the assignment as the founder typed it and the last tool's bare name. It is to show the person as drawn, their role and department, what they are doing now in plain words with its progress, their recent work and reports, their usage and cost, and actions: talk to them, or open their agent in the editor.

## GitHub

- Pull requests in the office: read them, review the diff, comment and edit. Merging stays with people.
- CI checks, issues, and agents as reviewers that comment on a pull request.
- Branch protection is followed.

## Notifications

- Desktop notifications from the desktop app.
- Slack, Telegram or email when an agent needs an approval, fails or finishes.

## Workspaces

- One office over several repositories, with a switcher.
- Secrets per agent, which no other agent sees.

## The app itself

- Updates itself, with signed builds for macOS and Windows.
- Backs up its database.

## Later, planned separately

- The container image, to run the office on a server.
- Codespaces in place of an IDE, for working on the code from the office.

## Open questions

- **The top role.** Whether there is always exactly one CEO, and who may change whose role, the CEO's own included.
- **Roles.** Which C-level roles exist besides CEO and CTO, and whether a company can name its own.
- **Reviews.** Whether a change to another department's agent is reviewed in the office, as a pull request in the workspace, or both.
