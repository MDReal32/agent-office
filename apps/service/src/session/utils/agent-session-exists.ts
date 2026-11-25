import { getSessionInfo } from "@anthropic-ai/claude-agent-sdk";

/**
 * Whether Claude Code still has the session on disk to resume, among the workspace's sessions.
 */
export const agentSessionExists = async (sessionId: string, workspaceRoot: string) =>
  (await getSessionInfo(sessionId, { dir: workspaceRoot })) !== undefined;
