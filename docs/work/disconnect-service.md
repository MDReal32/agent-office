# The service that disconnects a repository while the office runs

- **State:** midway, stopped by the office. Only the work loop's hold is written.
- **With:** the builder

## Goal

The owner of an office home says yes in a window on the page, the repository's agents save and stop, and the repository leaves the office without a restart. Its folder is moved to `.state/disconnected/<name>`, and nothing is deleted. The steps on disk exist already (`remove_repository`, `commit_removed_repository`). This task adds the service, its routes, the event, the types in `libs/api`, the whole-office tests and the docs.

## Done

- `WorkService` can hold the projects of a repository that is leaving: `hold(projects)` keeps anything new from starting there, stops a preparation of one of them and gives `StepOrder::Save` to their running steps. `let_go(projects)` lifts it. `count_running_in(projects)` says how many steps still run. The hold is in memory only, so it is gone after a restart, and it is not the owner's pause.
- `startable()` leaves out tasks whose project the office no longer has. They rest, and their rows stay.
- Checked for this part: `cargo fmt --check` and `cargo clippy --all-targets -- --deny warnings` pass. `cargo test --no-fail-fast` ended with one target failed: `tests/setup_terminal.rs`, which stops with "Operation not permitted" when it opens a terminal inside the sandbox. Whether it passes there without this change was not run.

## Next

1. Types in `apps/server/src/connect`: `disconnection_state.rs` (`Asked`, `Stopping`, `Disconnecting`, `Failed { problem }`), `disconnection.rs`, `disconnection_answer.rs`, and `home_requests.rs` with `HomeRequests { connection, disconnection }` behind one `Arc<Mutex<…>>` that both services share.
2. The connector takes `requests: Arc<Mutex<HomeRequests>>` instead of `asked`, and `home: Arc<HomeReaderService>`, which the disconnector shares.
3. `repository_disconnector_service.rs` with `ask`, `accept`, `turn_down`, `describe_disconnected.rs`, the exceptions `disconnection_gone` and `disconnection_under_way`, `disconnection_controller.rs`, new `CannotAsk` and `DisconnectError` variants, and a poll interval in `constants.rs`.
4. `OfficeEvent::DisconnectionChanged` as `disconnection.changed`, the router, `build_office_state.rs`, `office_state.rs`, and `keep_office_new.rs` waiting while a repository is being disconnected.
5. `libs/api/src/disconnection/`, the event constant and its type, and the exports in `main.ts`.
6. `apps/server/tests/disconnect_repository.rs` for every point of the task's "Done means", with the helpers of `tests/connect_repository.rs` moved into `tests/support` and a home with a main repository added to `tests/support/work_office.rs`.
7. docs/01 "An office home" and a new dated section at the end of docs/04. Check `docs/06-own-work.md` for what it says about held projects.
8. All checks of `apps/server` and `libs/api`, and the running app's `GET /v1/disconnection`. Then delete this file.

## Found out

- `validate_home_config` refuses `repos:` together with the home's own `work.projects`. A home with a working main repository so has an empty `repos:`. The check for the main repository must come before the check for a connected name, and the list of connected names can be empty.
- `remove_repository` looks at the folder before `office.yml`, so `ask` checks the name against `config.repos` itself.
- `put_back_unfinished` runs at every start already (`launch/find_office_to_start.rs`, `multirepo/start_multirepo.rs`). A journal begun with `begin_journal(root)` needs no further wiring.
- A flattened `Stopping { running_agents }` would write `runningAgents` twice next to the fact of the same name. The plan is one live `running_agents` on `Disconnection` and a `Stopping` without fields.
- The whole-office tests call `office.tick()` by hand. The disconnector so gives Save itself through `hold` and polls `count_running_in`, and doesn't wait for a tick.
- The home of `WorkOffice::start_home_of` is not a git repository. For real submodules start as `home_beside_a_blog` does, connect `blog` through the connector, and disconnect then.
- `FakePullRequests::fail_git(Some(word))` fails every git call whose arguments have that word. It is how a step of the disconnect is failed partway.

## Settled

- The order of the refusals in `ask`: not an office home, the main repository (`layout.main_repository()` is `repos/<name>`), not a key of `repos:` in `office.yml`, another request open.
- An open disconnect of any state refuses a connect and a second disconnect. An open connect of any state refuses a disconnect.
- After the hold: wait with `tokio::select!` on the call-off, and call `let_go` in every ending.
- `accept` starts a `Failed` request again. Only `Stopping` and `Disconnecting` answer 409.
- `DELETE` clears `Asked` and `Failed`, and calls off `Stopping`. What it answers in `Disconnecting` is open.
