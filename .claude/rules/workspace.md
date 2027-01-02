---
description: The repository names no workspace, and what holds in the test workspace; holds for every task
---

# The Workspace

- **Never name a workspace.** Nothing in this repository names a particular workspace or its organization: not code, config, docs, examples, commits, package names, environment variables or markers. Say "the workspace", "the test workspace" or "the source monorepo", and use example values such as `example-org`. No file here holds the test workspace's path.
- **The test workspace is a separate repository with its own rules**, which bind any change made there. Change it only on a branch of its own and only for what the task needs, and never push to its main branches. Its `.env` and secrets are a founder's: ask before touching them and never print their values.
