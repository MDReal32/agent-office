---
paths:
  - "apps/server/src/work/**/*"
  - "apps/server/tests/work_*.rs"
---

# The Office's Own Work

- `docs/06-own-work.md` says how a feature goes from one line to a release. Read the section you change: who may write what, what happens when something fails, the brain, the plan's limits, what a request holds, folders and ports, handoffs, talking with the owner, threads, ideas or Discord.
- Its settings in `office.yml` are in `docs/02-workspace-contract.md` under "The office's own work".
- What an agent is given with its work is sent again on every turn. When you add to a prompt, keep it short, and give what grows with every feature a limit.
- An agent reads and writes only its own repository, and the builder never touches the tester's tests. The code enforces that, so never move such a check into a prompt.
