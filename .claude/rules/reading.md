---
description: What to read and print; holds for every task
---

# Reading and Checking

All an agent reads or prints is sent again on every later turn, so read what the task needs and no more, and never leave out a check for it.

- The rules in `.claude/rules/areas` name the doc and section for the code you are in. Most tasks need one section or none. For anything else list a page's headings with `grep -n '^#' docs/<page>` and read the section you need.
- Search first, then read the part you need. Read a whole file when it is short or you change much of it, and never read it twice.
- Leave out lock files, `dist`, `build`, `target` and `node_modules`.
- Do independent reads, searches and checks in one turn.
- Run the checks of the project you changed, and print what failed or the end, not all that passed.
