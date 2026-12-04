import type { Options } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_SESSION_MARKER } from "../../session/const";
import { AGENT_DRAFT_INSTRUCTIONS, AGENT_DRAFT_MODEL } from "../const";
import { AGENT_DRAFT_JSON_SCHEMA } from "../schema/agent-draft-json-schema";

/**
 * Drafting reads nothing and runs nothing: it has no tools and none of the workspace's or founder's
 * settings, keeps no session, and answers only through the structured output.
 */
export const buildAgentDraftOptions = (
  workspaceRoot: string,
  environment: Record<string, string | undefined>,
  abortController: AbortController
) =>
  ({
    cwd: workspaceRoot,
    env: { ...environment, ...OFFICE_SESSION_MARKER },
    settingSources: [],
    tools: [],
    persistSession: false,
    model: AGENT_DRAFT_MODEL,
    systemPrompt: AGENT_DRAFT_INSTRUCTIONS,
    outputFormat: { type: "json_schema", schema: AGENT_DRAFT_JSON_SCHEMA },
    abortController
  }) satisfies Options;
