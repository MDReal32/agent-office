import type { CanUseTool, Options } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_SESSION_MARKER, PM_INSTRUCTIONS, PM_MODEL } from "../const";

/**
 * The session runs from the workspace root with only the project's settings, so it loads the same
 * agent files, rules, `CLAUDE.md` files and hooks a terminal session there does, and none of the
 * founder's personal settings. Its environment carries `OFFICE_SESSION_MARKER`, so the office-activity
 * hook leaves this session to the SDK.
 */
export const buildSessionOptions = (
  workspaceRoot: string,
  environment: Record<string, string | undefined>,
  canUseTool: CanUseTool
) =>
  ({
    cwd: workspaceRoot,
    env: { ...environment, ...OFFICE_SESSION_MARKER },
    settingSources: ["project"],
    model: PM_MODEL,
    permissionMode: "default",
    canUseTool,
    agentProgressSummaries: true,
    systemPrompt: { type: "preset", preset: "claude_code", append: PM_INSTRUCTIONS }
  }) satisfies Options;
