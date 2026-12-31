# The service that disconnects a repository while the office runs

- **State:** midway. The service, its routes, its event and the types for the page are written. The whole-office tests and the docs are not.
- **With:** the builder

## Goal

The owner of an office home says yes in a window on the page, the repository's agents save and stop, and the repository leaves the office without a restart. Its folder is moved to `.state/disconnected/<name>`, and nothing is deleted. The steps on disk exist already (`remove_repository`, `commit_removed_repository`). This task adds the service, its routes, the event, the types in `libs/api`, the whole-office tests and the docs.

## Done

- `WorkService` can hold the projects of a repository that is leaving: `hold(projects)` keeps anything new from starting there, stops a preparation of one of them and gives `StepOrder::Save` to their running steps. `let_go(projects)` lifts it. `count_running_in(projects)` says how many steps still run. The hold is in memory only, so it is gone after a restart, and it is not the owner's pause.
- `startable()` leaves out tasks whose project the office no longer has. They rest, and their rows stay.
- `RepositoryDisconnectorService` in `apps/server/src/connect` with `ask`, `accept` and `turn_down`, and its routes in `disconnection_controller.rs`: `GET /v1/disconnection`, `POST /v1/disconnection/{id}/accept` and `DELETE /v1/disconnection/{id}`, for the superadmin alone.
- Both services share `HomeRequests` behind one lock, so the office asks about one repository at a time. The refusals are new `CannotAsk` variants: `NotHome`, `Main`, `NotConnected`, `Unanswered` and `Records`.
- `OfficeEvent::DisconnectionChanged` is written as `disconnection.changed`.
- An update of the office waits while a repository is being connected or taken out.
- `libs/api/src/disconnection/` holds `RepositoryDisconnection`, its states, the answer of the route and `DISCONNECTION_ROUTE`. `OFFICE_EVENT.disconnectionChanged` and `DisconnectionChangedEvent` are the event's side of it. The client's `reduceOfficeEvent` keeps the event as `disconnectionChange`, for the window to ask again.
- Checked for this part: `cargo fmt --check`, `cargo clippy --all-targets -- --deny warnings`, the unit tests of `connect`, `events` and `update`, and `cargo test --test connect_repository` pass. No test drives the disconnector yet. Typecheck, lint and test of `@agent-office/api` and `@agent-office/client` pass through Nx.
- The helpers of `tests/connect_repository.rs` are in `tests/support` now, one file each: `connecting.rs`, `home_beside_a_blog.rs` with `REPOSITORIES`, `describe_blog_app.rs` with `BLOG_OFFICE`, and `changes_since.rs` (unix only). `WorkOffice::home()` stands in place of the free `home(&office)`. `connector`, `asked` and `say_yes` stayed in `tests/connect_repository.rs`. `cargo test --test connect_repository` passed afterwards, 12 of 12. Nothing else was checked after this move: not fmt, not Clippy, not the whole `cargo test`.

## Next

1. `apps/server/tests/disconnect_repository.rs` for every point of the task's "Done means", and a home with a main repository added to `tests/support/work_office.rs`. Neither is written yet, and the first line of the plan below is done. The plan for the rest is below.
2. docs/01 "An office home" and a new dated section at the end of docs/04. Check `docs/06-own-work.md` for what it says about held projects.
3. All checks of `apps/server` and `libs/api`, and the running app's `GET /v1/disconnection`. Then delete this file.

## Found out

- `validate_home_config` refuses `repos:` together with the home's own `work.projects`. A home with a working main repository so has an empty `repos:`. The check for the main repository must come before the check for a connected name, and the list of connected names can be empty.
- `remove_repository` looks at the folder before `office.yml`, so `ask` checks the name against `config.repos` itself.
- `put_back_unfinished` runs at every start already (`launch/find_office_to_start.rs`, `multirepo/start_multirepo.rs`). A journal begun with `begin_journal(root)` needs no further wiring.
- A flattened `Stopping { running_agents }` would write `runningAgents` twice next to the fact of the same name. So there is one live `running_agents` on `Disconnection` and a `Stopping` without fields.
- The whole-office tests call `office.tick()` by hand. The disconnector so gives Save itself through `hold` and polls `count_running_in`, and doesn't wait for a tick.
- The home of `WorkOffice::start_home_of` is not a git repository. For real submodules start as `home_beside_a_blog` does, connect `blog` through the connector, and disconnect then.
- `FakePullRequests::fail_git(Some(word))` fails every git call whose arguments have that word. It is how a step of the disconnect is failed partway.
- `HomeReaderService::show` wakes the Discord server's keeper, which puts the channel of a project the office no longer has into the archive. The disconnector needs nothing of its own for Discord.
- `FakePullRequests::fail_git` compares whole arguments. For a `blog` the connector added, the words that fail a disconnect partway are `list` (`worktree list`, before anything changes), `rm` and `--remove-section`. `repair` and `--unset-all` are never reached there: such a repository has no worktrees, and it holds its own `.git` folder, so `move_git_folder` isn't called.
- `ScriptedClaude` records a turn when the turn starts. `play_good_agent` never answers a coordinator's turn, so a script for these tests answers them itself, as `connecting()` in `tests/connect_repository.rs` does.
- `WorkService::activate_features` skips held projects, so a feature queued for a held repository stays queued.
- A home with a main repository has `office:`, `multirepo: main: repos/shop` and its own `work.projects`, and no `repos:`. Its layout is `OfficeLayout::of_home(&home, Some("repos/shop"))`. `is_of_home()` holds through `office:`, so the disconnector is wired there.
- `validate_home_config` also refuses `sign-in: github-org` beside `office:`. The test workspace's `office.yml` has that key, so a home with a main repository can't take that file's text as it is: write its config by hand, as `HOME` in `work_office.rs` does, with `multirepo:` and the `SHOP` project.
- For the route test, `RosterOffice` sends as the superadmin with `send` and as a member with `office.office.request(method, path, &office.member, None)`. It runs over the test workspace, which is no office home, so `state.disconnector` is `None` there: `GET` answers `{ "disconnection": null }` and the other two answer 404 for the superadmin.

## The plan for the tests

- Move into `tests/support`, one file for each: `connecting.rs`, `home_beside_a_blog.rs` with `REPOSITORIES`, `describe_blog_app.rs` with `BLOG_OFFICE`, and `changes_since.rs` (unix only). Add `WorkOffice::home()` in place of the free `home(&office)`. `connector`, `asked` and `say_yes` stay in `tests/connect_repository.rs`. Run `cargo test --test connect_repository` again afterwards, which had 12 tests passing.
- Add to `work_office.rs` a home made from a shop that stays its main repository. It proves `CannotAsk::Main` for `shop` and `Shop`, and `NotConnected` with an empty list for another name.
- A helper `home_of_two(script)`: `home_beside_a_blog`, `describe_blog_app`, say "connect blog", accept through `office.state.connector`, wait until the connection is gone. The disconnector is `office.state.disconnector`.
- One of two, live: the facts of `ask("blog")`, and nothing on disk changed by asking. After yes: the request is gone, the owner is told where the folder is, `office.yml` is byte for byte what it was before the connect, the last commit is `chore: disconnect blog`, `.gitmodules` has no `blog`, the folder is in `.state/disconnected/blog`, and a subscribed page got a floor plan and a brief without `blog`.
- A running step: two semaphores, one that holds blog's build and one that holds its save. After accept the steps have a save, the state is Stopping and the folder is still in `repos/blog`. A second blog feature and a shop feature are queued, the shop one passes, and the count of blog's turns stays the same. The save is let through, and only then the folder moves. The rows of blog's features and tasks are still there.
- Calling off in Stopping: the same gates, `turn_down`, nothing changed on disk, and the blog's feature then passes.
- The master seat: two to one, the next coordinator turn has the folder `home/repos/shop`, the same session and no master prompt. One to zero, starting from `home_beside_a_blog` and disconnecting `shop`: the folder is `home` and the session is the same. Not known yet: whether `home.read()` and the floor plan work with no repository at all.
- A failed step: for each of `list`, `rm` and `--remove-section` the state is `Failed`, nothing changed on disk and the office still has two projects. Then `fail_git(None)` and a second accept works.
- Cut short: `begin_journal`, `remove_repository` without `commit`, drop the journal, then `put_back_unfinished(&home)` puts everything back.
- Refusals: not connected with the list of names, a connect open refuses a disconnect and the other way round, and `WorkOffice::start` has no disconnector.
- `RosterOffice`: `GET /disconnection` answers the superadmin with `{ "disconnection": null }`, a member gets 403 on all three routes, and accept with an unknown id answers 404.
- `DELETE` in Asked: nothing changed on disk, and an accept afterwards answers 404.

## Settled

- The order of the refusals in `ask`: not an office home, the main repository (`layout.main_repository()` is `repos/<name>`), not a key of `repos:` in `office.yml`, another request open.
- A name is matched with the keys of `repos:` without regard to upper and lower case, and the key's own spelling is used from then on.
- An open disconnect of any state refuses a connect and a second disconnect. An open connect of any state refuses a disconnect. A refusal says `Busy` when something runs, and `Unanswered` with the name when a window waits for the owner.
- After the hold: wait with `tokio::select!` on the call-off, and call `let_go` in every ending.
- `accept` starts a `Failed` request again. Only `Stopping` and `Disconnecting` answer 409.
- `DELETE` clears `Asked` and `Failed`, and calls off `Stopping`. In `Disconnecting` it answers 409, since the folder is being moved and it is too late.
