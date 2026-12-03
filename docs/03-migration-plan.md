# Migration plan

This page is the step-by-step plan for moving the office's code out of the monorepo it was built in (the **source monorepo**) into this repository, keeping its git history, and then making it workspace-agnostic. The steps run in order; each ends in something that can be checked before the next starts. The source monorepo is also the first **test workspace**, so the office is proven against it before anything is removed there.

The commands use two placeholders: `$SOURCE` is the path of a checkout of the source monorepo, and `$SOURCE_URL` its clone URL.

## 1. Prerequisites

Install `git-filter-repo` (`brew install git-filter-repo`), use Node 26, and use the same Yarn version as the source monorepo (its `packageManager` field), so the lockfile and the Nx setup carry over without surprises.

## 2. Filter a fresh clone

`git filter-repo` refuses to run on a working checkout, and it rewrites everything it touches, so it runs on a fresh clone in a scratch folder, never on `$SOURCE`.

```bash
git clone --no-local "$SOURCE_URL" /tmp/office-filtered
cd /tmp/office-filtered
git filter-repo \
  --path apps/server/office/ \
  --path apps/client/office/ \
  --path libs/office-api/ \
  --path .claude/hooks/office-activity/ \
  --path-rename apps/server/office/:apps/service/ \
  --path-rename apps/client/office/:apps/page/ \
  --path-rename libs/office-api/:libs/api/ \
  --path-rename .claude/hooks/office-activity/:plugin/hooks/office-activity/
```

Every file the office has today was created under one of these four paths or moved between them (the shared event and floor-plan types moved from the service into the API library), so these paths keep the whole history of the code; check it with `git log --stat` on a few files. Commits that touched nothing else survive whole; commits that also touched other parts of the monorepo keep only their office part. Rewritten commits lose their signatures, which is expected. Check `git filter-repo --help` for the installed version before running, and in particular how it treats signed commits.

The office's docs pages and its job record (the handoffs) stay behind on purpose: they describe the office as part of the source monorepo. Read them there as source material for the decisions, and write this repository's own docs instead of carrying them over.

## 3. Join it with this repository

This folder already holds the plan. Make it a repository, commit the plan, then merge the filtered history in as an unrelated history:

```bash
cd ~/Projects/agent-office
git init -b master
git add README.md CLAUDE.md docs && git commit -m "docs: plan the standalone agent office"
git remote add filtered /tmp/office-filtered
git fetch filtered
git merge --allow-unrelated-histories filtered/develop
git remote remove filtered
```

The two trees don't overlap, so the merge has no conflicts. Creating the GitHub repository and pushing to it is a founder's call; ask first.

## 4. Scaffold the workspace around the code

Add the root files the projects need: `package.json` (Yarn workspaces over `apps/*`, `libs/*` and `plugin`, Node 26 in `engines`), `nx.json`, `biome.json`, `tsconfig.base.json`, `.gitignore`, `.editorconfig` and `.env.example`. Copy each from the source monorepo and trim it to what these projects use, rather than generating new ones, so the settings the code was written against stay the same.

## 5. Make it build on its own

Rename the packages to `@agent-office/service`, `@agent-office/page` and `@agent-office/api`, and their imports with them. Replace the two dependencies on other source-monorepo libraries: copy the HTTP headers setup into the service, and give each project a plain Vite config in place of the shared Vite helper. Drop the source monorepo's dependency entries that no longer apply, run `yarn install`, and then:

```bash
yarn nx run-many -t build lint test
```

Everything that passed in the source monorepo must pass here before the next step. This step changes no behaviour.

## 6. Make it workspace-agnostic

Replace each hardcoded assumption with the [workspace contract](02-workspace-contract.md):

| Today                                                               | Becomes                                                   |
| ------------------------------------------------------------------- | --------------------------------------------------------- |
| `findWorkspaceRoot(process.cwd())` searching for `nx.json`          | `OFFICE_WORKSPACE`, checked at start                      |
| The coordinator's person file and model in `session/const.ts`       | `coordinator` in `office.yml`                             |
| The coordinator and agent instructions naming the workspace's paths | The office's generic text plus `coordinator.instructions` |
| The assistant's person file path                                    | `assistant.person` in `office.yml`                        |
| The room of each department in `floor-plan/const.ts`                | `rooms` in `office.yml`                                   |
| The GitHub organization in `auth/const.ts`                          | `sign-in.github-org` in `office.yml`                      |
| The HR role's writable directories, programs and queue              | `writers` in `office.yml`                                 |
| History under the workspace's `.claude/office/history`              | `OFFICE_DATA_DIR`                                         |
| The admin panel's `ADMIN_EMAIL` and `ADMIN_PASSWORD`                | GitHub sign-in only; the first person in is superadmin    |
| The hook's session marker named after the workspace                 | `AGENT_OFFICE_SESSION`                                    |

Load `office.yml` once in the `workspace` module, validate it with zod, and inject the parsed settings where the constants are used today, so the modules change only in where their values come from. Keep the tests passing at each replacement, and add tests for the loader's errors. When this step is done, a search of the tree for the source monorepo's name finds nothing.

## 7. Build the plugin

Check Claude Code's plugin documentation for the installed version first: the plugin manifest, how a plugin declares hooks and refers to its own scripts, the marketplace file, and how a workspace adds a private GitHub marketplace and enables a plugin from it. Then turn `plugin/` into the plugin, with the hook registered on the five events listed in the [workspace contract](02-workspace-contract.md#the-plugin), and add the marketplace file to this repository. The hook's own code keeps working as it does; only its marker and its address variable are renamed.

## 8. Serve the page from the service

Make the built office one process: the service serves the page's build with Express's `static()` on its own port, 3500, keeps the API under its prefix, and answers other page routes with the page's `index.html`. Development keeps the page's Vite dev server on port 3000 with its proxy. Move the ports from 3010 and 3510 to 3000 and 3500 in the configs, `.env.example` and the hook's default address. Check that the built page signs in, streams events and loads images from port 3500 alone.

## 9. Prove it against the test workspace

In the test workspace, on a branch of its own and following that repository's own rules: add `.claude/office/office.yml` and the coordinator instructions file, enable the plugin, and keep the old in-repo hook switched off for the test so sessions don't report twice. Point `OFFICE_WORKSPACE` at it, start the service and the page, and check that the office looks and behaves as it did: the rooms and desks, a chat with the coordinator, a directly addressed agent, a writer request waiting for a clean checkout, and a Claude Code session started by hand in the workspace showing up through the plugin.

## 10. Remove the office from the source monorepo

Once step 9 passes, one pull request in the source monorepo, following its rules for branches, docs and records, removes what moved: the three projects and their lockfile entries, the hook and its five entries in `.claude/settings.json`, the two `.claude/launch.json` entries, the office lines in `.env.example`, the history folder's ignore line, and the docs pages about the office, keeping one short page that says the office is a separate project and how to enable it. The `office.yml` and coordinator instructions from step 9 land in the same pull request. Changes to that repository's real `.env` are a founder's to approve.
