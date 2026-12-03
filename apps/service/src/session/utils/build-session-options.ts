import type { CanUseTool, McpSdkServerConfigWithInstance, Options } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_TOOLS_SERVER, PROPOSE_AGENT_TOOL_NAME } from "../../roster/const";
import { OFFICE_SESSION_MARKER, SEARCH_TOOLS } from "../const";
import type { SessionRole } from "../types/session-role";

/**
 * A session runs from the workspace root with only the project's settings, so it loads the same
 * agent files, rules, `CLAUDE.md` files and hooks a terminal session there does, and none of the
 * founder's personal settings. Its environment carries `OFFICE_SESSION_MARKER`, so the office-activity
 * hook leaves the session to the SDK. It names `SEARCH_TOOLS`, so it has them in every Claude Code
 * build. `role` is PM or the agent it runs as, with any settings laid over the project's, and
 * `resume` the session from before a restart, null for a new one. `officeTools` are the office's own
 * tools, which need no approval, since they only show something on the page; an agent uses them only
 * when its file lists them.
 */
export const buildSessionOptions = (
  workspaceRoot: string,
  environment: Record<string, string | undefined>,
  canUseTool: CanUseTool,
  resume: string | null,
  role: SessionRole,
  officeTools: McpSdkServerConfigWithInstance
) =>
  ({
    cwd: workspaceRoot,
    env: { ...environment, ...OFFICE_SESSION_MARKER },
    settingSources: ["project"],
    agent: role.agent,
    model: role.model,
    permissionMode: "default",
    canUseTool,
    allowedTools: [...SEARCH_TOOLS, PROPOSE_AGENT_TOOL_NAME],
    mcpServers: { [OFFICE_TOOLS_SERVER]: officeTools },
    agentProgressSummaries: true,
    includePartialMessages: true,
    systemPrompt: { type: "preset", preset: "claude_code", append: role.instructions },
    resume: resume ?? undefined,
    settings: role.settings
  }) satisfies Options;
