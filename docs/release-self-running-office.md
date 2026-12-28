# The release: an office that runs itself

The text for the pull request of `feat/office/edit-agents-and-rooms` to `master`, which waits for a git remote; see [what is blocked](blocked.md).

## Red flags

- **Permissions.** Agents now work without anybody watching: they push branches and open pull requests in the projects named in `office.yml`, with the GitHub sign-in of the computer the office runs on. They can't merge to the main branch. Protect that branch on GitHub as well.
- **Signing in.** The whole server was written anew in Rust, sign-in included.
- **Stored data.** The office's database gets new tables at the first start. Going back to an older office with it wasn't tried, so copy `agent-office.db` before updating.
- **Secrets.** Two Discord bot tokens are saved in that database. The ones used for testing must be replaced before real use.

## What is new

**The office works by itself.** Write one line, such as "shop: add a wish list". Agents plan it, build it, review each other's code, and use the app like a person to test it. At the end of the day you get one pull request to merge, or a message saying it isn't ready and why. It stops by itself before the Claude limit is used up and goes on when the limit resets. It does nothing of this until a project is named in `office.yml`.

**You can talk with it on Discord.** The coordinator writes with you there, and with nobody else. The office's own chat and Discord show the same conversation, pictures included. It answers once after you stop typing, sends news at most once an hour, and nothing between 00:00 and 09:00 unless production is down.

**You can read along.** Each feature has a thread in Discord where the agents talk, and what you write there is final. Ideas for the product come as posts with two buttons, "Build it" and "No".

**The office is one small program.** It no longer needs Node while it runs, and takes about 15 MB of memory while nobody works.

**Agents and rooms can be changed on the page.** There are ready templates for engineering and business roles, everyone can hire an agent, and the superadmin changes them. Each agent has a backup model for when its own has no limit left.

**The office can study the company** and write a brief that every agent reads before it decides something.

## Screenshots

None: alpha doesn't exist for this project, and the new part shows itself in Discord.

## What was tried

- **On a real Discord server, with the two bots there were then:** both connected, and made the channels and roles. A direct message got one answer and appeared once in the office; a message and a picture from the office appeared in Discord. An idea was rejected with its button, and its post was tagged and closed. A second start made nothing twice.
- **With real agents, on the smaller model:** three small features of a throwaway shop, each from one line to the release pull request without a person. GitHub was a stand-in. The first showed that agents took one refused command for a ban on all commands, so its tester needed three tries, and that a gap the agents agreed on in their thread was built by nobody. Both were put right, and the next two features passed at the first try, in about two minutes each. The coordinator understood plain sentences, split a line into two features, and kept its one message up to date.
- **With real agents in a copy of a real project:** one small feature, planned, built and merged in about eight minutes. It showed that agents couldn't install packages, that a reviewer approved what it couldn't check, and that colleagues who didn't see the finished branch ordered it a second time. All three were put right: installing was tried again in the same sandbox, the other two with scripted agents. The feature's test and release weren't reached.
- **With scripted agents, real git and stand-ins for GitHub and Discord:** a feature from one line to its release pull request; pausing at 85 % also when the agent doesn't react; going on after the reset; a restart in the middle; a task that keeps failing; a builder who tries to change the tester's tests; strangers who write to the bot; Discord being away.
- **In a browser:** the page with its chat, agents, rooms, templates and brief, on wide and narrow screens. Other agents tried to break it, and what they found was fixed.

## Known risks, and what wasn't checked

- Real agents have built only small features yet, and never against the real GitHub. Begin with a small feature in a project that doesn't matter much.
- Agents' commands can read `~/.yarnrc.yml`. A token in there should become a variable.
- Alpha, phones, ClickUp and Linux weren't tried for real.
- The office notices that production is down only while it runs itself.
- The rest is in [what is blocked](blocked.md).

## How to take it back

Open this pull request after merging it, press **Revert**, and merge the pull request that opens. Then put back the copy of `agent-office.db` made before the update.

To stop only the office's own work, write "pause", or take `work` out of `office.yml` and start the office again.

## Decided without you

The reasons are in [the decisions](04-decisions.md). Those you may see differently:

- Agents hand in ideas while they work; nobody asks them for some every day.
- A project without alpha isn't released unless its settings allow it.
- The coordinator replies in simple English, whichever language you write in.
- The bot does without *Message Content Intent*: tag the coordinator in threads until you turn it on.
- When production is down, the office tells you, but starts nothing by itself.

## Parked, waiting for you

[What is blocked](blocked.md) lists it: a git remote, a new bot token, taking *Administrator* from the bot, and the office's own work in a real workspace.
