import type { Options } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_SESSION_MARKER } from "../../session/const";
import { HIRE_DESCRIPTION_MAX_TURNS, HIRE_DESCRIPTION_MODEL, HIRE_DESCRIPTION_TOOLS } from "../const";
import { HIRE_DESCRIPTION_JSON_SCHEMA } from "../schema/hire-description-json-schema";

/**
 * HR writes the hire's words as herself, with her agent file's instructions, and with the workspace's
 * project settings so she follows its rules. She may only read, keeps no session, and answers through
 * the structured output. She isn't run as her agent, since an agent's tools would leave out the one
 * that gives the structured output.
 */
export const buildHireDescriptionOptions = (
  workspaceRoot: string,
  environment: Record<string, string | undefined>,
  instructions: string,
  abortController: AbortController
) =>
  ({
    cwd: workspaceRoot,
    env: { ...environment, ...OFFICE_SESSION_MARKER },
    settingSources: ["project"],
    systemPrompt: { type: "preset", preset: "claude_code", append: instructions },
    tools: HIRE_DESCRIPTION_TOOLS,
    allowedTools: HIRE_DESCRIPTION_TOOLS,
    persistSession: false,
    model: HIRE_DESCRIPTION_MODEL,
    maxTurns: HIRE_DESCRIPTION_MAX_TURNS,
    outputFormat: { type: "json_schema", schema: HIRE_DESCRIPTION_JSON_SCHEMA },
    abortController
  }) satisfies Options;
