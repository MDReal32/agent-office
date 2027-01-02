# Two tests of the Discord server fail now and then on a busy machine

- **State:** waiting, no feature yet
- **With:** the office

## Goal

`tells_what_discord_refused_once_and_tries_again_by_itself` in `apps/server/tests/work_discord_server.rs` passes always, and so does `drops_a_wish_from_before_it_knew_to_keep_off_the_server` in `apps/server/tests/work_discord_clean.rs`.

## Next

Have the test look at what `say()` returns as well as at the notes, or wait in a way that can't miss one. Then look at the other tests that call `say()` and wait for a note.

## Found out

- It passes alone. With 24 runs at once, 7 of 48 failed, each after the full 40 seconds.
- The office is right: `say()` in `tests/support/work_office.rs` ends with `told()`, which takes the notes away. When Discord's refusal comes before `say()` returns, the note the test waits for is gone, and it is told only once.
- The second one failed once beside four other groups of tests, and passed twelve times alone. `write()` returned two notes where the test expects one: the answer, and already the news that the channels are moved, which the bot sent before `write()` took the notes away.
