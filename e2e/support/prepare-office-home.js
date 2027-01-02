import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { installClaudeStandIn } from "../../tools/try-office/install-claude-stand-in.js";
import { HOME_REPOSITORIES } from "./const.js";
import { installHoldingStandIn } from "./install-holding-stand-in.js";

const AUTHOR = ["-c", "user.name=Example", "-c", "user.email=owner@example.org", "-c", "commit.gpgsign=false"];

const HOME_GITIGNORE = ".env\nworktrees/\n.state/\n";

/** What a home's `office.yml` says before its repositories, with a comment the office has to leave alone. */
const HOME_CONFIG = `# This folder is an office home: its repositories are in repos/.
office:
  name: Example Office
  owner: octocat
coordinator:
  agent: coordinator
company:
  time-zone: Asia/Baku
`;

const PEOPLE = {
  shop: { name: "Kamran", gender: "male", hair: "short", top: "#1d4ed8" },
  blog: { name: "Aysel", gender: "female", hair: "bun", top: "#0f766e" }
};

const ROLES = { coordinator: "The repository comes first.", web: "You build pages.", server: "You build services." };

const git = (directory, ...words) =>
  execFileSync("git", words, { cwd: directory, stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" }).trim();

const write = (file, text) => {
  mkdirSync(join(file, ".."), { recursive: true });
  writeFileSync(file, text);
};

const describeWork = name =>
  [
    "work:",
    "  model: sonnet",
    "  projects:",
    `    ${name}:`,
    "      app:",
    "        start: open index.html",
    "        url: http://localhost:4000",
    "      release-without-alpha: true",
    ""
  ].join("\n");

const describePerson = ({ name, gender, hair, top }) =>
  [
    "person:",
    `  name: ${name}`,
    `  gender: ${gender}`,
    `  look: {"skin": "#c98e64", "hair": "${hair}", "hairColor": "#1c1410", "top": "${top}", "bottom": "#1e293b", "glasses": false, "beard": false}`,
    ""
  ].join("\n");

/**
 * A small repository with a remote of its own, cloned where the office keeps a home's repositories. Its `.env` and its
 * office are not committed, as an owner's unsaved changes aren't.
 */
const createRepository = ({ origins, workspace, name, hasOffice }) => {
  const remote = join(origins, `${name}.git`);
  const repository = join(workspace, "repos", name);
  git(origins, "init", "--quiet", "--bare", "-b", "main", remote);
  git(origins, "clone", "--quiet", remote, repository);
  write(join(repository, "e2e", "first.spec.ts"), "test('it opens');\n");
  git(repository, "add", "--all");
  git(repository, ...AUTHOR, "commit", "--quiet", "--message", "first");
  git(repository, "push", "--quiet", "origin", "HEAD:main");
  write(join(repository, ".env"), `SECRET_OF=${name}\n`);
  if (hasOffice) {
    write(
      join(repository, ".claude", "office", "office.yml"),
      `coordinator:\n  agent: coordinator\n${describeWork(name)}`
    );
  }
  for (const [id, text] of Object.entries(ROLES)) {
    const person = id === "coordinator" && PEOPLE[name] ? describePerson(PEOPLE[name]) : "";
    write(
      join(repository, ".claude", "agents", `${id}.md`),
      `---\nname: ${id}\ndescription: Does ${id} work.\nmodel: haiku\n${person}---\n\n${text}\n`
    );
  }

  return git(repository, "rev-parse", "--verify", "HEAD");
};

/** Writes the repository into the home's git the way the office does when it connects one. */
const addSubmodule = ({ workspace, name, commit }) => {
  const path = `repos/${name}`;
  const address = `https://github.com/example-org/${name}.git`;
  git(workspace, "submodule", "--quiet", "add", "--force", "--name", name, "--", address, path);
  git(workspace, "config", "--file", ".gitmodules", `submodule.${name}.ignore`, "all");
  git(workspace, "add", "--force", "--", ".gitmodules");
  git(workspace, "update-index", "--cacheinfo", `160000,${commit},${path}`);
};

/**
 * An office home of its own in the temporary folder, as `agent-office --multirepo` leaves one: its `office.yml` with
 * the `repositories` it has connected, each a git repository in `repos/` with an office, agents and a remote of its
 * own, and the home a git repository that has them as submodules in its first commit. With `main`, the home was made
 * from that repository: its work is in the home's own file, and `office.yml` doesn't list it. The stand-in for Claude
 * Code is in the folder's `home`, which is the office's `HOME` and not the office home. With `holdsAnswers`, it keeps
 * its answer to “connect later” back until the test lets it go, and `answers` says how.
 */
export const prepareOfficeHome = ({ repositories = HOME_REPOSITORIES, main, holdsAnswers = false } = {}) => {
  const folder = mkdtempSync(join(realpathSync(tmpdir()), "agent-office-e2e-"));
  const home = join(folder, "home");
  const workspace = join(folder, "office");
  const origins = join(folder, "origins");
  mkdirSync(home);
  mkdirSync(origins);
  mkdirSync(join(workspace, "repos"), { recursive: true });
  installClaudeStandIn(home);
  const answers = holdsAnswers ? installHoldingStandIn(home) : undefined;

  git(workspace, "init", "--quiet", "--initial-branch", "main");
  const names = main ? [main, ...repositories] : repositories;
  for (const name of names) {
    const commit = createRepository({ origins, workspace, name, hasOffice: name !== main });
    addSubmodule({ workspace, name, commit });
  }

  const mark = main ? `multirepo:\n  main: repos/${main}\n` : "";
  const entries = repositories.flatMap(name => [
    `  # The ${name} is ours.`,
    `  ${name}:`,
    `    github: example-org/${name}`
  ]);
  const repos = entries.length > 0 ? ["repos:", ...entries, ""].join("\n") : "";
  write(join(workspace, "office.yml"), `${HOME_CONFIG}${mark}${main ? describeWork(main) : ""}${repos}`);
  write(join(workspace, ".gitignore"), HOME_GITIGNORE);
  git(workspace, "add", "--force", "--", ".gitignore", "office.yml");
  git(workspace, ...AUTHOR, "commit", "--quiet", "--message", "chore: create the office home");

  return { folder, home, workspace, databaseFile: join(workspace, ".state", "agent-office.db"), answers };
};
