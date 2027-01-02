# A feature takes fewer and larger steps

- **State:** waiting as #27. The owner wants it right after [the memory of the code](memory-of-the-code.md), before setup with departments
- **With:** the office

## Goal

A feature of middle size is ready in about one 5-hour window of work, and as good as today. Features still go one after another, and no check is left out.

## Next

Plan it, with these points:

1. The plan cuts a feature into as few tasks as it can, each something a person could look at. Two parts that one builder would do in one go are one task.
2. What is found missing while a feature is built goes into the task that is open. It becomes a task of its own only when none is open any more, and all such leftovers together are one.
3. Before a leftover becomes a task, the office compares it with the tasks there are.
4. The next task of a feature goes on in the builder's session while that session is small enough, so that the code isn't read again. Otherwise a new one begins with the handoff.
5. One thorough review at the end of the feature, then the test. A task that touches signing in, permissions, secrets or the deletion of data keeps a review of its own.

Measure the next feature as below and write the numbers here.

## Found out

The disconnect took 32 hours from 2026-12-31 15:57, and wasn't tested by then. About 10 of them were work, the others were limits, a sleeping computer, and the owner's stops.

- It had eleven tasks. Reviews took about two hours. One found a sentence in the window that was false after some failures, so reviews stay.
- Five tasks were leftovers found on the way. With their reviews they took almost three hours. One needed no change, and two say the same.
- The window and the chat command both needed only the service, and still waited for each other.
- A builder's run had 52,000 to 113,000 tokens in its context before its first change to the code. That was often a quarter to half of its time.
- On 2027-01-02 a tester waited with `sleep 540` for a test run that was over after four minutes. The run had been started in the background, and Claude Code says by itself when such a command ends. Tell every agent to end its turn or wait for that word, never to sleep for a fixed time.
