import { FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX } from "@agent-office/api";

import { FOUNDERS_ROOM, LOBBY_ROOM } from "../floor-plan/const";

export const RESERVED_ROOM_IDS = [FOUNDERS_ROOM.id, LOBBY_ROOM.id];

export const RESERVED_AGENT_PREFIXES = [FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX];

export const TOOLS_SEPARATOR = ", ";

export const RUN_DRAFT_QUERY = Symbol("RUN_DRAFT_QUERY");

export const AGENT_BRIEF_MAX_LENGTH = 4000;

export const AGENT_DRAFT_MODEL = "sonnet";

export const AGENT_DRAFT_TIMEOUT_MS = 120_000;

/**
 * How much of the workspace's `CLAUDE.md` a draft is given, so a long one can't crowd out the request.
 */
export const PROJECT_NOTES_MAX_LENGTH = 20_000;

export const PROJECT_NOTES_FILE = "CLAUDE.md";

export const CLAUDE_CODE_TOOLS = [
  "Read",
  "Grep",
  "Glob",
  "Edit",
  "Write",
  "Bash",
  "WebSearch",
  "WebFetch",
  "NotebookEdit",
  "TodoWrite"
];

export const AGENT_DRAFT_INSTRUCTIONS = [
  "You design Claude Code subagents for a software team's agent office, where each agent sits at a desk in a room, in its department, drawn as a person.",
  "Answer only with the agent, in the structured output asked for. Don't use any other tool.",
  "id: a short lowercase hyphenated role name, such as frontend-programmer, unlike any agent the office already has.",
  "description: one or two sentences saying what the agent does and when Claude Code should hand it work, since Claude Code reads it to choose an agent.",
  "model: null to use the session's model, or opus for hard reasoning, sonnet for everyday work, haiku for quick simple work.",
  `tools: the fewest Claude Code tools the role needs, from ${CLAUDE_CODE_TOOLS.join(", ")}; an empty list gives it every tool. A role that only reads and reports gets no Edit, Write or Bash.`,
  "person: a believable first name unlike the other agents' names, a gender, and a look: hex colours for skin, hair, top and bottom, a hair style, glasses, and a beard only for a man.",
  "instructions: the agent's system prompt in Markdown, written to the agent as \"You are…\": its role, what it owns, how it works in this workspace, what it hands back, and what it leaves to others. Ground it in the workspace's own notes when they are given."
].join("\n");
