---
paths:
  - "**/*.md"
---

# Docs

- Write short, plain sentences. Say each thing once, on the page it belongs to, and link to it from the others.
- When a change makes a section wrong, change that section in the same commit, and take out what is no longer true.
- `docs/04-decisions.md` is settled: don't reopen a decision, and ask only about its open questions. A new one gets a dated section at the end, with the reason and what lost, in a few sentences for each point.
- What can't be checked here goes into `docs/blocked.md` with the reason.
- Keep Markdown tables aligned, every column padded so its pipes line up.
- A rule in `.claude/rules` has frontmatter. `paths` names the files it is about, and it loads only with them. Leave `paths` out only when the rule holds for every task, because it is then sent with each.
