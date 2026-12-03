import { FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX } from "@agent-office/api";

import { FOUNDERS_ROOM, LOBBY_ROOM } from "../floor-plan/const";

export const RESERVED_ROOM_IDS = [FOUNDERS_ROOM.id, LOBBY_ROOM.id];

export const RESERVED_AGENT_PREFIXES = [FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX];

export const TOOLS_SEPARATOR = ", ";

export const RUN_DRAFT_QUERY = Symbol("RUN_DRAFT_QUERY");

export const OFFICE_TOOLS_SERVER = "office";

export const PROPOSE_AGENT_TOOL = "propose_agent";

/**
 * The name Claude Code gives the office's tool, which an agent file lists in its `tools` to use it.
 */
export const PROPOSE_AGENT_TOOL_NAME = `mcp__${OFFICE_TOOLS_SERVER}__${PROPOSE_AGENT_TOOL}`;

export const PROPOSE_AGENT_DESCRIPTION = [
  "Opens an agent in the founders' Rooms and agents editor on the office page, filled in, for them to check, change and save. Use it instead of pasting an agent into the chat.",
  "Give the whole agent: a new one, or with `changing` set to a saved agent's id, that agent as it should be after the change.",
  "`roomId` is the room its department belongs to, an existing one or a new one the founders create on save, null for an agent with no department.",
  "`note` says in a sentence or two what to check before saving. Nothing is saved until a founder saves it."
].join(" ");

export const AGENT_DRAFT_MESSAGE_MAX_LENGTH = 4000;

export const AGENT_DRAFT_MAX_MESSAGES = 40;

export const AGENT_INSTRUCTIONS_MAX_LENGTH = 50_000;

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
  "A founder tells you in a conversation what agent they want, and how to change it. After their newest message, answer with the whole agent as it should now be, keeping everything they didn't ask to change, and a short reply.",
  "Answer only in the structured output asked for. Don't use any other tool.",
  "reply: one or two sentences to the founder saying what you drafted or changed, or one question when the request is too unclear to draft.",
  "roomId: the office room the agent's department belongs to, an existing one when one fits, otherwise a new short lowercase hyphenated room id such as engineering; null only when the agent has no department.",
  "department: one of that room's departments when one fits, otherwise a new short lowercase hyphenated id such as frontend.",
  "id: a short lowercase hyphenated role name, such as frontend-programmer, unlike any agent the office already has. When the founder is changing a saved agent, keep its id.",
  "description: one or two sentences saying what the agent does and when Claude Code should hand it work, since Claude Code reads it to choose an agent.",
  "model: null to use the session's model, or opus for hard reasoning, sonnet for everyday work, haiku for quick simple work.",
  `tools: the fewest Claude Code tools the role needs, from ${CLAUDE_CODE_TOOLS.join(", ")}; an empty list gives it every tool. A role that only reads and reports gets no Edit, Write or Bash.`,
  "person: a believable first name unlike the other agents' names, a gender, and a look: hex colours for skin, hair, top and bottom, a hair style, glasses, and a beard only for a man.",
  "instructions: the agent's system prompt in Markdown, written to the agent as \"You are…\": its role, what it owns, how it works in this workspace, what it hands back, and what it leaves to others. Ground it in the workspace's own notes when they are given."
].join("\n");
