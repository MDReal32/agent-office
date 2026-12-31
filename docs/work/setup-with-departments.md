# A project's setup recommends departments, and the owner sees it

- **State:** waiting, feature #11, right after #3
- **With:** the office

## Goal

A project without a finished setup of the newest kind goes through it: when it is connected, and also after an update when the office knew the project before. The whole plan is [step 9 of the roadmap](../08-roadmap.md#step-9-setup-that-prepares-a-repository), and the feature's request says how it shows. Both hold; where they differ, the request wins.

- The Setup icon is there from the first second until the owner has finished the setup, and then until they have opened the result once.
- A setup that waits opens its window by itself, on every device. A change on one shows on the others at once.
- A newly connected project stays closed until its setup is finished. In a project the office already works on, work goes on.
- Nothing asks for approval of what is written, and there is no budget of tokens.

## Next

Plan it.

## Found out

- Today's preparation (`apps/server/src/work/preparation`) runs by itself after an update and its icon goes when it ends. It was over before the owner looked, so they never saw it. A raised `PREPARATION_VERSION` makes it run again in projects that had it.
- When a new repository is closed, tests that connect one and use it at once must finish its setup first.
