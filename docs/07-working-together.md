# Working together

Several work on the agent office at the same time: the office itself with its coordinators, its agents and the subagents these start, and a Claude Code session the owner talks with. This page says how each knows what the others do, and how a task goes from one to another. All of it is in `docs`, so whoever has the repository has everything.

## Where to look

| Question                                        | Page                                              |
| ----------------------------------------------- | ------------------------------------------------- |
| What is open, who has it and how far is it      | One file for each piece of work in [`work`](work) |
| What the owner wants next                       | [Roadmap](08-roadmap.md)                          |
| What was decided, and why                       | [Decisions](04-decisions.md)                      |
| What nobody could check, or waits for the owner | [What is blocked](blocked.md)                     |
| How a part works                                | The other pages, by their name                    |

What git and a running office show is newer than a page. When they differ, believe them and correct the page.

## Who does what

- **The office** plans, builds, reviews and tests, one feature after another. Its coordinator talks with the owner.
- **The session** tries the running office out, passes on what it finds, tests finished work once more, builds it and puts it in place of the running version. It leaves code alone that the office is working on.
- **The owner** alone merges, releases, deletes data and gives new rights.

## A piece of work

Each open piece of work has a file of its own, `docs/work/<what-it-is>.md`. Two that work at once then never change the same file. It is short, and says only what the next one needs:

```markdown
# What will be different, in one line

- **State:** waiting, planned, in work, sent back, blocked or in test, with the feature's number
- **With:** who has it now, such as the office's builder or the session

## Goal

What the owner asked for, what is decided and what must not change.

## Done

What is finished, each with its commit or the check that proves it.

## Next

The very next step, so that somebody who knows nothing else can go on.

## Found out

Causes, dead ends and traps, so nobody goes there twice.
```

- **Before you start,** list `docs/work` and read the file of your task. Look at the names of the others too: one may touch what you change.
- **When something changes,** write it down in the same commit as the work: a step is done, it is sent back, a cause is found, a run ends in the middle.
- **When you hand it on,** set who has it now and write the next step. The words alone must be enough, since the other doesn't know your conversation.
- **When it is finished,** move what lasts to the page it belongs to and delete the file. Git keeps it.

## Subagents

A subagent starts without your conversation. Give it the path of the work's file, its own part in one sentence, what it may change and what it must bring back. It reports to you, and you write what it found into the file, so two never write to one file at once.

## What stays apart

- **A reviewer and a tester judge the work itself.** They read the goal, and never take "Done" as a proof.
- **Whoever may not write in the repository** says what changed in its answer, and the one it answers writes it down.
- **This repository is public.** No secret, address, id, name of another project or of a person goes into these pages.
