import { describe, expect, it } from "vitest";

import { isWriterFileAllowed } from "./is-writer-file-allowed";

const PATHS = [
  "docs/departments",
  ".claude/agents",
  "docs/06-how-we-work",
  "docs/templates",
  "docs/handoffs/departments"
];

const ROOT = "/workspace";

describe("isWriterFileAllowed", () => {
  it.each([
    "/workspace/docs/departments/hr/RULES.md",
    "docs/departments/qa/roles/e2e/RULES.md",
    "/workspace/.claude/agents/hr-policy.md",
    "/workspace/docs/06-how-we-work/02-agent-office/00-agent-office.md",
    "/workspace/docs/templates/job.md",
    "/workspace/docs/handoffs/departments/departments/2026-11-30-hr-policy-x.md",
    "/workspace/docs/departments/../departments/hr/README.md"
  ])("allows %s", filePath => {
    expect(isWriterFileAllowed(ROOT, PATHS, filePath)).toBe(true);
  });

  it.each([
    "/workspace/apps/server/office/src/main.ts",
    "/workspace/.claude/rules/git.md",
    "/workspace/.claude/settings.json",
    "/workspace/docs/departments",
    "/workspace/docs/departments-extra/x.md",
    "/workspace/docs/handoffs/store/x.md",
    "/workspace/docs/departments/../../.claude/hooks/department-access",
    "../outside/docs/departments/x.md",
    "/etc/passwd",
    "/workspace",
    ""
  ])("denies %s", filePath => {
    expect(isWriterFileAllowed(ROOT, PATHS, filePath)).toBe(false);
  });

  describe.runIf(process.platform === "win32")("with Windows paths", () => {
    const WINDOWS_ROOT = "D:\\workspace";

    it.each([
      "D:\\workspace\\docs\\departments\\hr\\RULES.md",
      "docs\\departments\\qa\\roles\\e2e\\RULES.md",
      "D:/workspace/.claude/agents/hr-policy.md"
    ])("allows %s", filePath => {
      expect(isWriterFileAllowed(WINDOWS_ROOT, PATHS, filePath)).toBe(true);
    });

    it.each([
      "D:\\workspace\\docs\\departments-extra\\x.md",
      "D:\\workspace\\docs\\departments\\..\\..\\.claude\\settings.json",
      "E:\\workspace\\docs\\departments\\hr\\RULES.md"
    ])("denies %s", filePath => {
      expect(isWriterFileAllowed(WINDOWS_ROOT, PATHS, filePath)).toBe(false);
    });
  });
});
