import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { createScriptedPrompter } from "../testing/create-scripted-prompter";
import { installOfficeLocally } from "./install-office-locally";

const OFFICE_PACKAGE = { name: "@agent-office/cli", version: "1.2.3" };

const createCheckout = () => {
  const workspace = mkdtempSync(join(tmpdir(), "office-install-"));
  execFileSync("git", ["init", "--quiet"], { cwd: workspace });
  return workspace;
};

const readManifest = (workspace: string) => JSON.parse(readFileSync(join(workspace, "package.json"), "utf8"));

describe("installOfficeLocally", () => {
  it("installs nothing when the office runs from a checkout of its repository", async () => {
    const workspace = createCheckout();
    const { prompter, said } = createScriptedPrompter([]);

    await installOfficeLocally(prompter, workspace, { name: "@agent-office/root", version: "0.0.0" }, {});

    expect(said).toEqual([
      "The office runs from a checkout of its repository, so it isn't installed into the workspace."
    ]);
  });

  it("keeps an office the workspace already holds, adds the scripts and ignores node_modules", async () => {
    const workspace = createCheckout();
    writeFileSync(
      join(workspace, "package.json"),
      JSON.stringify({ name: "app", devDependencies: { "@agent-office/cli": "1.0.0" } })
    );
    const { prompter, said } = createScriptedPrompter([]);

    await installOfficeLocally(prompter, workspace, OFFICE_PACKAGE, {});

    expect(said).toContain("Kept the workspace's @agent-office/cli 1.0.0");
    expect(readManifest(workspace).scripts).toEqual({
      "agent-office": "agent-office",
      "agent-office:setup": "agent-office setup"
    });
    expect(readFileSync(join(workspace, ".gitignore"), "utf8")).toBe("# Dependencies\nnode_modules/\n");
  });
});
