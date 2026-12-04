import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { findNewWorkspaceRoot } from "./find-new-workspace-root";

const createFolder = () => realpathSync(mkdtempSync(join(tmpdir(), "office-root-")));

const createSubfolder = (root: string) => {
  const subfolder = join(root, "packages/app/src");
  mkdirSync(subfolder, { recursive: true });
  return subfolder;
};

describe("findNewWorkspaceRoot", () => {
  it("answers the git checkout's root before a monorepo's inside it", async () => {
    const repository = createFolder();
    execFileSync("git", ["init", "--quiet"], { cwd: repository });
    mkdirSync(join(repository, "packages"), { recursive: true });
    writeFileSync(join(repository, "packages/package.json"), JSON.stringify({ workspaces: ["*"] }));

    expect(await findNewWorkspaceRoot(createSubfolder(repository))).toBe(repository);
  });

  it("answers the nearest monorepo root outside git, from its workspaces or pnpm's file", async () => {
    const npmMonorepo = createFolder();
    writeFileSync(join(npmMonorepo, "package.json"), JSON.stringify({ workspaces: { packages: ["packages/*"] } }));
    const pnpmMonorepo = createFolder();
    writeFileSync(join(pnpmMonorepo, "pnpm-workspace.yaml"), "packages: ['packages/*']\n");

    expect(await findNewWorkspaceRoot(createSubfolder(npmMonorepo))).toBe(npmMonorepo);
    expect(await findNewWorkspaceRoot(createSubfolder(pnpmMonorepo))).toBe(pnpmMonorepo);
  });

  it("answers the folder itself outside git and monorepos, past a package without workspaces", async () => {
    const folder = createFolder();
    writeFileSync(join(folder, "package.json"), JSON.stringify({ name: "single" }));

    expect(await findNewWorkspaceRoot(folder)).toBe(folder);
  });
});
