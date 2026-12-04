import { createSdkMcpServer } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_TOOLS_SERVER } from "../const";
import type { OfficeTools } from "../types/office-tools";

/**
 * Gives each session an office tools server with no tools.
 */
export const FAKE_OFFICE_TOOLS: OfficeTools = {
  createServer: () => createSdkMcpServer({ name: OFFICE_TOOLS_SERVER })
};
