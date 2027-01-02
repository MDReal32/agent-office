# Agents remember the code between runs

- **State:** waiting as #26. The owner gave it priority: it is the very next feature after the repository's disconnect, before [faster features](faster-features.md) and setup with departments
- **With:** the office

## Goal

A run finds the right places at once and doesn't learn the project anew. The owner asked for "some memory thing", Markdown or a vector database.

The owner wanted `docs` to be that memory and sees that it fails.

## Decided

Proposed by the session, and the owner can still change it: Markdown in the project's own repository, beside its brain. It can be read and corrected by anyone, goes through git with the code, and needs no second model and no more memory on the owner's computer. A vector database is worth a try only when search by words is shown to miss things.

## Done

- `agent-office reading` counts what builders took in before their first change, by project and day, from the transcripts Claude Code keeps: distinct files read, calls of Read, Grep, Glob and Bash, and characters taken in. Runs without a change are counted separately. See [What a builder reads](../06-own-work.md#what-a-builder-reads).

## Next

1. The owner runs `agent-office reading` in the workspace and notes the medians as the measure from before the pages. Agents can't run it: the transcripts are outside their folders and hold file contents from every run.
2. One short page for each part of the code: what it does, its main files and types, how it is tested, and what surprised somebody there.
3. An agent gets only the list of pages with one line each, and opens what its task needs.
4. Whoever changes a part corrects its page in the same commit, and the review looks at it.
5. Each page names the commit it was checked at. The office says so when its files changed since, and when a file it names is gone. The code is right when both differ.
6. Once the pages are in use, run `agent-office reading` again. The pages stay only if builders read clearly less.

## Found out

- The brain keeps vision, decisions, rules and lessons, and handoffs keep what a task did. Neither says where things are in the code.
- In the 32 hours of the disconnect, `repository_disconnector_service.rs` was opened in 19 runs, `docs/01-architecture.md` in 13 and `tests/support/work_office.rs` in 10.
- Agents do look into `docs`: all 24 builder's runs of the disconnect did. They still opened 182 code files 384 times, and 202 of these were files an earlier run had already opened.
- `docs` holds about 206,000 characters, a third of them in `04-decisions.md`. The pages mostly say how the product works and why, hardly where something is in the code.
- Nothing notices when a page no longer fits the code, so an agent has to read the code anyway.
- A note the session writes reaches the office only with the next version it delivers. Until then the office doesn't know it, so a better way for notes alone belongs to this work.
