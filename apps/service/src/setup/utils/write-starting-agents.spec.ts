import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { findOfficeRoot } from "../../workspace/utils/find-office-root";
import { writeStartingAgents } from "./write-starting-agents";

const OFFICE_ROOT = findOfficeRoot(import.meta.dirname);

describe("writeStartingAgents", () => {
  it("writes HR into a new agents folder", () => {
    const agentsDirectory = join(mkdtempSync(join(tmpdir(), "office-setup-")), ".claude", "agents");

    expect(writeStartingAgents(OFFICE_ROOT, agentsDirectory)).toEqual([{ fileName: "hr.md", written: true }]);
    expect(readFileSync(join(agentsDirectory, "hr.md"), "utf8")).toContain("propose_agent");
  });

  it("keeps the workspace's own HR", () => {
    const agentsDirectory = mkdtempSync(join(tmpdir(), "office-setup-"));
    mkdirSync(agentsDirectory, { recursive: true });
    writeFileSync(join(agentsDirectory, "hr.md"), "the workspace's own HR");

    expect(writeStartingAgents(OFFICE_ROOT, agentsDirectory)).toEqual([{ fileName: "hr.md", written: false }]);
    expect(readFileSync(join(agentsDirectory, "hr.md"), "utf8")).toBe("the workspace's own HR");
  });
});
