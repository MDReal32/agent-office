# Agent office

This repository is the agent office: a NestJS service and a React and three.js page that run Claude Code agents in a separate repository, the **workspace**, and draw them working in a 3D office. Start with [README.md](README.md), then the docs in order.

## Where things stand

The code has moved here with its history. Before any work, read [the migration plan](docs/03-migration-plan.md) and pick up at the first step that isn't done; `git log` and the repository's state show how far it got. [The decisions](docs/04-decisions.md) are settled: don't reopen them, and only ask about the questions listed there as open.

## Never name a workspace

The office is workspace-agnostic. Nothing in this repository names a particular workspace or its organization: not code, config, docs, examples, package names, environment variables or markers. Say "the workspace", "the test workspace" or "the source monorepo", and use example values such as `example-org` in examples. The office runs inside the test workspace, started there with `yarn agent-office`, so no file here holds its path.

## Working against the test workspace

The test workspace is a separate repository with its own rules, which bind any change made there. Change it only on a branch of its own and only for what the current step needs, and never push to its main branches. Its `.env` and secrets are a founder's: ask before touching them and never print their values.

## Conventions

- Everything in the repository is in English: code, comments, commits, branch names, pull requests and docs.
- Run tasks through Nx with Yarn: `yarn nx run <project>:<target>`, `yarn nx run-many -t build lint test`. Biome lints and formats, Vitest tests, Vite builds. Check a flag with `--help` instead of guessing it.
- Use Node 26.
- Commits follow Conventional Commits, `<type>(<scope>): <description>`, with no `Co-Authored-By` or other attribution trailer. Branches are named `<type>/<scope>/<description>`.
- Work on a branch and land it on `master` through a pull request. Never push to `master`, never force-push, and never merge a pull request yourself.
- Code style: one entity per file, one purpose per function, descriptive names over `utils` or `helpers`, guard clauses with braces, no empty `catch`, no `console.log` in application code, and no comments except a rare JSDoc for a hidden constraint or a single-line `// TODO:`.
- Before using a library API, check the installed version's types or docs; never code against a remembered API. This matters most for the Claude Agent SDK and Claude Code's plugin format, which change often.
- Markdown tables are kept aligned, every column padded so its pipes line up.
