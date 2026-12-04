import { describe, expect, it } from "vitest";

import { isWriterCommandAllowed } from "./is-writer-command-allowed";

const WRITER = { programs: ["git", "gh"], commands: ["yarn nx run docs:check"] };

describe("isWriterCommandAllowed", () => {
  it.each([
    "git status",
    "git fetch origin develop",
    "git switch --no-track -c docs/departments/x origin/develop^0",
    "gh pr create --base develop --assignee @me",
    "yarn nx run docs:check",
    "git add -A && git commit -m 'docs: x' && git push -u origin docs/departments/x",
    "git status; git diff --cached",
    "git diff | git apply --check",
    "git status || gh pr list",
    "git status\ngit diff",
    "git status && ",
    "git commit -F - <<'EOF'\ndocs: x $(not run) `nor this` > nor that\nEOF",
    "gh pr create --body-file - <<EOF\nbody\nEOF\ngit status"
  ])("allows %j", command => {
    expect(isWriterCommandAllowed(WRITER, command)).toBe(true);
  });

  it.each([
    "rm -rf docs",
    "cat file",
    "git status && rm -rf docs",
    "git status; rm -rf docs",
    "git status | sh",
    "git status\nrm file",
    "echo $(git status)",
    'git commit -m "$(cat file)"',
    "git log `whoami`",
    "git status > out.txt",
    "git show HEAD:a >> out.txt",
    "git apply < patch.diff",
    "git status & rm file",
    "gitx status",
    "yarnpkg add x",
    "yarn",
    "yarn exec rm -rf docs",
    "yarn node -e 1",
    "yarn dlx some-package",
    "yarn nx run docs:check --skip-nx-cache",
    "git status && yarn add x",
    "cat <<<word",
    "git commit -F - <<'EOF'\nbody\nEOF\nrm file"
  ])("denies %j", command => {
    expect(isWriterCommandAllowed(WRITER, command)).toBe(false);
  });

  it("allows nothing to a writer without programs or commands", () => {
    expect(isWriterCommandAllowed({ programs: [], commands: [] }, "git status")).toBe(false);
  });
});
