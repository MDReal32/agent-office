# An internal pull request is opened a second time

- **State:** waiting, no feature yet
- **With:** the office

## Goal

A task whose pull request is open already goes on with that one, and the log has no warning about it.

## Next

When `gh pr create` says that one exists for the branch, take its address and keep it with the task. Then a test in which the step ends badly after the pull request was opened, and the task runs again.

## Found out

- On 2027-01-01 task 17 opened its pull request at about 08:05, then its push to `agent-office/integration` broke off, and the task came back. At 13:48 the log said `an internal pull request can't be opened`, while the first one was still open. The review went on without it.
