# The owner's office runs its own finished work

- **State:** in work
- **With:** the session

## Goal

What the office has finished runs in the owner's office without waiting for a merge.

## Done

- 2026-12-31: the tip of `agent-office/integration`, `9e15a10`, was tested and built, and took the place of `c17a396`. The office was back after eleven seconds, and nobody was signed out.
- 2026-12-31: `8d8a0fe`, which also holds the shared docs, took its place.

## Next

When a feature is finished: test the tip of `agent-office/integration`, build it with `AGENT_OFFICE_COMMIT`, try it in a throwaway office, then run `<old program> replace <new program>` in the office's folder.

## Found out

- The updater builds the owner's branch whenever the running version doesn't hold its newest commit. A push there would take out finished work that isn't merged, unless a version that holds the pushed commit runs first.
- So a change on the owner's branch is first merged into the running version, built and started, and only then pushed.
