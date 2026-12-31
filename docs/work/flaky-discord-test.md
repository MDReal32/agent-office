# A test of the Discord server fails now and then on a busy machine

- **State:** waiting, no feature yet
- **With:** the office

## Goal

`tells_what_discord_refused_once_and_tries_again_by_itself` in `apps/server/tests/work_discord_server.rs` passes always.

## Next

Have the test look at what `say()` returns as well as at the notes, or wait in a way that can't miss one. Then look at the other tests that call `say()` and wait for a note.

## Found out

- It passes alone. With 24 runs at once, 7 of 48 failed, each after the full 40 seconds.
- The office is right: `say()` in `tests/support/work_office.rs` ends with `told()`, which takes the notes away. When Discord's refusal comes before `say()` returns, the note the test waits for is gone, and it is told only once.
