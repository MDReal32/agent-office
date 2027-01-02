# A colleague's answer is cut off when a step ends

- **State:** waiting, no feature yet
- **With:** the office

## Goal

A colleague who answers in a feature's thread finishes the answer, also when a step of the same task ends meanwhile.

## Next

Keep the office's own readers out of what `stop_leftover_programs` ends after a step: leave out the programs the office itself started for an answer, or wait for the answer first. Then a test in which an answer is under way in a task's folder while its step ends.

## Found out

- The log says `a colleague couldn't answer reason="Claude Code stopped with exit status: 143"`, or `signal: 9 (SIGKILL)`. On 2027-01-01 it was seen at 02:11, twice at 13:24, at 13:33 and at 13:37, and on 2027-01-02 at 00:37, 01:47, 02:12 and 03:02, for the coordinator, the builder and the reviewer: about every time a step ends while the thread is busy.
- `find_reading_place` in `apps/server/src/work/talk` lets a colleague read in the folder of the task. `take_step` in `apps/server/src/work/flow` calls `stop_leftover_programs` on that folder once the step is over, which ends every program whose working folder is in it: TERM first, then KILL.
- What the answer had used of the plan until then is lost, and it is asked for again.
