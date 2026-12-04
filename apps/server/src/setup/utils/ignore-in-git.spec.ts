import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { DATABASE_IGNORE_LINES } from "../const";
import { ignoreInGit } from "./ignore-in-git";

const ignoreDatabaseInGit = (checkout: string) => ignoreInGit(checkout, "agent-office.db", DATABASE_IGNORE_LINES);

const createCheckout = (gitignore?: string) => {
  const directory = mkdtempSync(join(tmpdir(), "office-setup-"));
  execFileSync("git", ["init", "--quiet"], { cwd: directory });
  if (gitignore !== undefined) {
    writeFileSync(join(directory, ".gitignore"), gitignore);
  }

  return directory;
};

describe("ignoreInGit", () => {
  it("adds the database after a blank line, once", async () => {
    const checkout = createCheckout("node_modules");

    await expect(ignoreDatabaseInGit(checkout)).resolves.toBe(true);
    await expect(ignoreDatabaseInGit(checkout)).resolves.toBe(false);
    expect(readFileSync(join(checkout, ".gitignore"), "utf8")).toBe(
      "node_modules\n\n# The agent office's database\nagent-office.db\nagent-office.db-*\n"
    );
  });

  it("creates the .gitignore, and leaves one that already ignores the database alone", async () => {
    const checkout = createCheckout();
    await ignoreDatabaseInGit(checkout);
    expect(readFileSync(join(checkout, ".gitignore"), "utf8")).toBe(
      "# The agent office's database\nagent-office.db\nagent-office.db-*\n"
    );

    const ignoring = createCheckout("*.db\n");
    await expect(ignoreDatabaseInGit(ignoring)).resolves.toBe(false);
    expect(readFileSync(join(ignoring, ".gitignore"), "utf8")).toBe("*.db\n");
  });

  it("leaves a folder that isn't a git checkout alone", async () => {
    await expect(ignoreDatabaseInGit(mkdtempSync(join(tmpdir(), "office-setup-")))).resolves.toBe(false);
  });
});
