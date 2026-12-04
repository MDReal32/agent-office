import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { COORDINATOR_INSTRUCTIONS } from "../const";
import { buildCoordinatorRole } from "./build-coordinator-role";

describe("buildCoordinatorRole", () => {
  let workspaceRoot: string;

  beforeEach(() => {
    workspaceRoot = mkdtempSync(join(tmpdir(), "office-coordinator-"));
  });

  afterEach(() => {
    rmSync(workspaceRoot, { recursive: true, force: true });
  });

  it("adds the workspace's instructions after the office's own, with its model", () => {
    writeFileSync(join(workspaceRoot, "coordinator.md"), "Read the handbook first.\n");

    expect(
      buildCoordinatorRole(workspaceRoot, { agent: "pm-coordinator", model: "opus", instructions: "coordinator.md" })
    ).toEqual({ model: "opus", instructions: `${COORDINATOR_INSTRUCTIONS}\n\nRead the handbook first.` });
  });

  it("gives only the office's instructions and no model when the workspace names none", () => {
    expect(buildCoordinatorRole(workspaceRoot, { agent: "pm-coordinator" })).toEqual({
      model: undefined,
      instructions: COORDINATOR_INSTRUCTIONS
    });
  });
});
