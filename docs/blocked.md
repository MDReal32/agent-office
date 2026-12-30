# What is blocked

What the office can't do yet, or couldn't be checked, and what it needs. Each entry waits for the owner; nothing else waits for it.

## Only the owner can do it

| What                                        | Why                                                                                | What to do                                                                                                                |
| ------------------------------------------- | ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| The pull request to `master`                | It holds everything built so far and stays open until development is finished      | Merge it. Until then the office works on the branch `office.yml` names                                                    |
| A new token for the Discord bot             | The present one went through a chat                                                | Reset it in the developer portal, then run `agent-office setup` where the office runs                                     |
| *Administrator* on the bot                  | It was given for testing                                                           | Remove it once the bot has [the permissions they need](06-own-work.md#discord)                                            |
| *Message Content Intent* off                | It can only be turned on in the developer portal                                   | Turn it on for the bot's application; until then what is written in a channel, a thread or under an idea must tag the bot |
| *Public Bot* on                             | As above                                                                           | Turn it off for the application                                                                                           |
| The office's own work in a real workspace   | It changes that workspace's `office.yml`, and its projects are the owner's to name | Add a `work` section, as [the contract](02-workspace-contract.md#the-offices-own-work) shows                              |
| A token in `~/.yarnrc.yml`                  | Agents' commands can read that file, since Yarn stops without it                   | Name a variable there instead, as [the office's own work](06-own-work.md#who-may-write-what) shows                        |
| Tickets in ClickUp                          | It needs a token                                                                   | Put it in the workspace's git-ignored `.env` under the name `token-variable` says                                         |
| The model Fable                             | The plan covers it only with paid credits, and spending is the owner's             | Nothing: agents go on with the backup model. Or buy credits                                                               |
| Merging, production releases, deleting data | Kept for the owner on purpose                                                      | Nothing                                                                                                                   |

## Not verified

| What                                                    | Why                                                                                                                                                                                                          |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A whole feature on a real GitHub repository             | Real agents took three small features to a release in a throwaway repository, and one in a copy of a real project to its merge; GitHub was a stand-in each time                                              |
| Agents that disagree, or find something missing, live   | The coordinator hands out what is missing as a task since the first live feature showed nobody did; in a real project it handed out finished work again, which was put right and passes with scripted agents |
| The channels per project on the real server             | The tasks' messages, threads, tags and what the owner writes there pass against the stand-in for Discord                                                                                                     |
| Cleaning a real Discord server                          | The clean, its report and the renaming of roles pass against the stand-in for Discord. The request that renames a role was read from `discord-api-types` 0.38.65, since the sandbox can't reach discord.com  |
| Testing on alpha and on a phone                         | The test workspace has no alpha environment, and no phone or simulator was at hand; both pass with scripted agents                                                                                           |
| ClickUp                                                 | No token                                                                                                                                                                                                     |
| The sandbox on Linux, and an app reached from inside it | Only macOS was at hand. Linux and WSL 2 also need `bubblewrap` and `socat`; Windows itself has no sandbox                                                                                                    |
| `--multirepo` on Linux and Windows                      | Only macOS was at hand                                                                                                                                                                                       |
| `--multirepo` with Discord connected                    | The office that was moved while its agents worked had no Discord                                                                                                                                             |
| The office updating itself on Linux and Windows         | Only macOS was at hand; the build command is run by `sh`, which Windows lacks                                                                                                                                |
| An update while an agent works                          | The version was swapped in an office at rest; that a restart loses no work is tested apart from it                                                                                                           |

## Left out

- **Agents have no pictures in Discord.** Discord loads them from a public address, and the office has none.
- **The release shows screenshots, no recording.** The browser tools the tester has save pictures only.
- **An outage is noticed only while the office runs.** A monitor on another machine is the safer way.
