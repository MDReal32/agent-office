# The office picks parked work up when its reason is gone

- **State:** waiting, feature #9
- **With:** the office

## Goal

A task that was parked for something missing goes on by itself once that is there. The owner doesn't have to write `resume`.

## Next

Find where a reason is kept and what would have to be looked at again, then plan it.

## Found out

- The test of #1 was parked because `office.yml` said neither how to start the app nor where its alpha is. The project's own `office.yml` has both since: `app.start`, `app.url` and `release-without-alpha: true`. The task stayed parked, and the coordinator went on telling the old reason.
