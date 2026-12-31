# Roadmap of the office

What the owner wants built, in their own words and in this order. The master coordinator hands it out, one step as one feature. What is open right now is in [`work`](work).

## Where it stands on 2026-12-31

| Step | What                                       | State                                                                                     |
| ---- | ------------------------------------------ | ----------------------------------------------------------------------------------------- |
| 0    | An office home with several repositories   | Done                                                                                      |
| 1    | Several projects at once                   | Done                                                                                      |
| 2    | Discord for several repositories           | Cleaning the server is built and running (#2). Marking it is running, its test waits (#1) |
| 3    | Docker mode                                | Not started                                                                               |
| 4    | The device app                             | Not started                                                                               |
| 5    | The 3D office as a building                | Not started                                                                               |
| 6    | Converting a repository's own agent setup  | Not started                                                                               |
| 7    | Useful work when the owner's tasks run out | Not started                                                                               |
| 8    | One full test, then everything is stopped  | The owner's to start                                                                      |
| 9    | Setup that prepares a repository           | In line as feature #11, right after #3                                                    |

## What holds for every step

- One step is one feature. The next begins when the one before has passed its test.
- The owner can't answer questions or test. Decide, and write the decision down: "docs/decisions.md" in the steps means `docs/04-decisions.md`.
- What was decided later wins over a step's text: the Discord layout is one `general` channel, one text channel per project and one `ideas` forum, with no categories; one bot does everything; a coordinator per repository and one master above them; `connect <name>` in the chat with a window that asks for the owner's yes. The decisions file has them all.
- "Agent room" and the fixed builds in the steps are the owner's test rooms outside this office. The office tests with throwaway folders and leaves them alone.
- What an agent's sandbox can't run, such as Docker, the iOS simulator or a real Discord server, is tested with stand-ins and written in `docs/blocked.md` as not verified, with the reason. It doesn't stop the step. Never say it works.
- The repository is public. No name of the owner's other projects, no address, id or token goes into code, docs, commits or pull requests.
- The office must still update itself after a step: `office.update` in the home's `office.yml` builds and starts it.

## Step 3: Docker mode

Build only this: Docker mode. Always multirepo. Same core as local, only the start is different. Don't start anything after it. Same test loop, with agent room as the tester.

**CONTAINER**

- One mount: /office. A named volume or a local folder, my choice. Nothing mounted: refuse to start and print the exact fix.
- No VOLUME line in the Dockerfile. No Docker socket. Not running as root. No secrets in the image. Works on Intel and ARM.
- Empty /office: create the structure. Existing files: only add what's missing, never overwrite.
- Give me a docker-compose.yml with restart: unless-stopped, and a .env.example.

**OFFICE_REPO (optional)**

- A link to my office repo. Empty /office: clone it with submodules and put each project on its main branch.
- Next starts: pull office.yml changes and never touch unfinished work.
- /office holds a different office: stop and say so.
- Changes to office.yml are committed and pushed back.
- The same office can't run in two places. Mark the active one with a heartbeat, and the second one stops and says where it's running.

**SETUP MODE (no GitHub or Claude login yet)**

- Only the web server and the Coordinator bot run. No agents, no 3D, no queue.
- Domain configured: the bot DMs me a one-time link to a small empty page with the GitHub code, a Copy button and an Open GitHub button. When I approve, the same page becomes the office.
- No domain: the bot DMs me the GitHub link and code directly. "new code" gives a fresh one.
- No Discord: print the link and code in docker logs.
- Use the normal gh device login, then the Claude login in the same place.
- The bot answers with fixed text here, no model.

**AFTER LOGIN**

- Save logins in /office/.state only, readable only by the office. Never print, log or commit them. Agents never get them: the office does push and PRs.
- A login breaks later: stay up, pause only what needs it, and send me the link again.

**ACCESS**

- Listen only on localhost by default. Opening it wider needs a setting in office.yml and a real login.

**BACKUP**

- Daily copy of .state without the logins, to a path I set. Push unfinished branches to GitHub.

DON'T BUILD: Mac app, iOS builds, extra floors, converting structures.

Decide yourself and log it in docs/decisions.md. Use a fake GitHub and Claude login for the automatic tests. Prove: start without a mount, empty volume, local folder, OFFICE_REPO, restart, image update, two offices on one repo, broken login. For the real login, prepare everything and send me one message when it needs me.

## Step 4: The device app

Build only this: a small device app that does jobs the office can't do where it runs, like iOS builds. Think Jenkins agent. macOS first, but keep the job interface open for other systems. Don't start anything after it.

**APP**

- Small menu bar app with a background daemon: status, current job, pause, quit, start at login. No 3D, no agents, no Claude.
- Easy to install on my own Mac without an App Store or a paid Apple certificate.

**PAIRING**

- I tell the coordinator "add my Mac", it gives a one-time code, and I enter it in the app. I can remove the device anytime, and that cuts it off immediately.
- The app connects out to the office. No open ports on the Mac. Reconnects by itself.
- Encrypted connection only, except on localhost.

**JOBS**

- Fixed job types only: build, run in simulator, run tests, tap through the app, screenshot, record video. No "run any command" job.
- I choose which job types and projects are allowed on this Mac.
- The office sends the exact commit as a bundle, so the Mac needs no GitHub login. Each job runs in its own folder, outside my own projects, and is cleaned up after.
- One job at a time, with a timeout and a cancel button.
- Send back live logs, result, screenshots and video.
- Signing keys stay in the Mac's keychain. Never copy or log them. Simulator builds must work without signing.

**OFFICE SIDE**

- Use the device only when a job needs it or when I ask. If the office itself runs on a Mac, do it there and don't ask for a device.
- Mac asleep or offline: the job waits, the task writes its handoff, everything else continues. Never ping me about it more than once.
- Show devices and their jobs in the web app.

**QA**

- QA can now ask for a simulator run, tap through the app like a user, and attach the video to the task and the release PR.

DON'T BUILD: Windows or Linux apps, store uploads, extra floors, converting structures.

Decide yourself and log it in docs/decisions.md. Test with the office in Docker and the app on this Mac, using a small throwaway iOS app: pair, build, tap through, video back, app quits mid-job, Mac offline, wrong code, removed device, a job type I didn't allow.

## Step 5: The 3D office as a building

Build only this: the 3D office as a building in multirepo mode. Don't start anything after it. Single mode looks the same as today.

**BUILDING**

- Repos fill the first floor first. When the next one doesn't fit, add a floor.
- A repo stays on one floor. If it grows and no longer fits, move the whole repo, never split its team. If one repo is bigger than a floor, it gets its own larger floor.
- The coordinator sits on the first floor and belongs to all projects.
- Each repo area shows its name and its own rooms. Use one accent color per project, the same one in tasks, ideas and Discord.
- Placement is stable: adding or removing a repo doesn't shuffle the others. Save the layout.
- Disconnected repo: its area becomes empty and can be reused.

**MOVING AROUND**

- Floor switcher, plus "go to project" and "go to agent".
- Outside view of the whole building. Click a floor to enter.
- From outside I can see which floors are working, waiting for the limit, or need me.
- Remember where I was last time.

**LIFE**

- What you see is real: working agents at their desks, discussing agents together, paused office dark, draft project as an empty area with boxes.
- Never show fake activity.

**PERFORMANCE**

- Fully draw only the floor I'm on. The others are simple or not drawn.
- Must stay smooth with 10 repos and 60 agents, and usable on a phone. When the tab is hidden, stop drawing.

DON'T BUILD: sharing agents, converting structures, new office functions.

Decide yourself and log it in docs/decisions.md. Test in a real browser with 1, 3 and 10 repos: add, remove, grow, restart, phone size. Show screenshots of each and the measured frame rate.

## Step 6: Converting a repository's own agent setup

Build only this: converting a repo's own agent setup to the office layout. Don't start anything after it.

**WHEN**

- During setup, when the scan finds agents or rules that aren't in office style: other .claude layouts, AGENTS.md, CLAUDE.md rules, Cursor or Copilot rules, custom agent folders.
- The window opens as usual: chat left, form right, filled with the mapped values. Show old → new for each one, and mark what you guessed.
- The chat asks: "I found your own setup. Adapt it to the office layout?"

**YES**

- Convert on a branch in that repo. Never on master. It reaches master with that project's next release PR.
- Keep the meaning: roles, rules, tool limits, models. Never give an agent more permissions than it had.
- Can't map something: keep it in a notes file and tell me in the chat. Never drop it silently.
- Don't delete the old files if other tools still use them. Say which ones stay and why.
- Hooks, commands and MCP servers: list them and leave them off until I approve them in the form.

**NO**

- Don't change any file in the repo. The office keeps the mapping on its side.
- If the original files change later, update the mapping and tell me what changed.
- I can convert later by telling the coordinator.

**ALWAYS**

- The repo must still work alone with normal Claude Code, without the office.
- Undo: one command to the coordinator brings the old structure back.
- Running it twice changes nothing.

DON'T BUILD: sharing agents between repos, other new features.

Decide yourself and log it in docs/decisions.md. Test on throwaway repos: AGENTS.md only, custom agent folder, Cursor rules, mixed, broken files, yes, no, undo, and run twice. Then compare agents before and after: same task, and no new permissions.

When this passes, test the whole feature once from zero in agent room: empty Docker → login → connect 2 repos → one task each → release PRs. Send me one short report: what works, what doesn't, what's not verified.

## Step 7: Useful work when the owner's tasks run out

Build only this: useful work when my own tasks run out. Don't start anything after it.

**GOALS**

- I can give a project a goal in my own words: "make our shop the best one for book readers". Save it in the project. I can change or stop it anytime.
- The coordinator turns it into features one at a time and creates the tickets. Work from a goal follows the normal flow: review, QA, alpha, release PR.

**WHEN THE QUEUE IS EMPTY, in this order**

1. Next feature from a goal
2. Another project that has work
3. Real improvements: bugs QA finds, crashes, speed, ugly screens
4. Prototypes of the agents' best ideas
- My new message always goes first. Never invent work just to use tokens, like pointless refactors.

**PROTOTYPES**

- Start only from day 4 of the weekly limit window, with weekly usage under 50%. Stop at 70%. Keep these numbers in office.yml.
- One at a time, on its own branch. Finish it with a video before starting the next.
- Post in that project's #ideas: a 30-60 second video of it really working, one line on why it's useful, and its size. Too big for Discord: compress it, or post an office link.
- My 👍: ticket, then build it properly through the full flow. Never ship the prototype code as it is.
- My comment with a better option: redesign it and post a new video in the same post. No limit on rounds.
- My 👎: close it and remember why. No reaction: it stays, no pings.
- A prototype never enters a release PR without my 👍.

**REPORT**

- Once a week, one message: what shipped, what waits for my reaction, how much limit went unused.

Decide yourself and log it in docs/decisions.md. Test with simulated usage and dates: day 3, day 4 at 49% and 51%, stop at 70%, my task arriving mid-prototype, 👍, 👎, a comment with a redesign, and an oversized video.

## Step 9: Setup that prepares a repository

Feature #11 since 2026-12-31, when the owner said: "Force departments next. And I didn't even saw setup icon. I said when upgrades and there is no setup run setup." So it also runs after an update for the repositories the office has, and the icon stays until the owner has seen the result. Where this text and the feature differ, the feature wins. Don't add it again.

In the owner's words:

- "I have a huge token burning. I need u discuss and add later as an installation rule where before starting its preparing and improving docs. Adds strict structure that making token usage less."
- "Add template departments and when installing recommend departments and roles. Ask user if wants any extra."
- "It must be something like cross platform usage. Meaning if setup required it forces independent where u came from. Which device used and in 1 changing small thing affects others in realtime."
- "No token budget. It's does given task. Just using departments forces optimize."
- "If setup begin its begin and user forced to finish it. Alongside able to run office. Meaning he can't use connected until setup finish."
- "Everything written into docs I mean I don't wanna approve writings."

What that comes to:

- **When:** by itself when a repository is connected and when a new office first starts, and by hand for a repository that is there already. Repositories that work today stay open.
- **Study:** the office reads the repository, says in short what it is, and recommends departments and roles from the templates, each with its reason.
- **Choice:** the page shows the recommended roles ticked, all others to add, the repository's own agents as kept, and a field for anything extra.
- **Writing, without asking for approval:** three short layers of rules under `docs/departments`, for everybody, for a department and for a role, with a map of the repository. An agent reads its own three files and nothing else. A lower layer only narrows the one above. Thinking roles run on opus, doing roles on sonnet. Docs that git has as they are may be made better; nothing uncommitted and no agent that is there is overwritten.
- **Live:** the setup lives on the server. Every device shows it as it stands, after any sign-in, and a change on one shows on the others at once.
- **Closed until finished:** no task starts in that repository and its agents don't answer, while the rest of the office works.
- **When Claude can't be asked:** the step can be tried again or finished by hand with a basic set, so nobody is locked out.
