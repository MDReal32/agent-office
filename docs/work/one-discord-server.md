# A Discord server belongs to one office, and a bot to one running office

- **State:** in test, feature #1; its test (task 5) waits for its turn
- **With:** the office's tester

## Goal

An office marks its server and keeps off one that another office uses, until the owner says "continue here", "new server" or "not this server". The decisions are in [the section of 2026-12-29](../04-decisions.md).

## Done

- Built and reviewed. An office with a server of its own ran it for real on 2026-12-31: it marked the server and connected.

## Next

Run the feature's test with the start command in `office.yml`.

## Found out

- Taking a server over from another office was never tried on the real Discord.
