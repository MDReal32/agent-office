import type { AGENT_DRAFT_AUTHOR } from "../const";

export type AgentDraftAuthor = (typeof AGENT_DRAFT_AUTHOR)[keyof typeof AGENT_DRAFT_AUTHOR];
