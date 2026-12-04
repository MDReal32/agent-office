import { AGENT_DRAFT_AUTHOR, type AgentDraftMessage } from "@agent-office/api";

export const describeDraftMessage = ({ author, text }: AgentDraftMessage) =>
  `${author === AGENT_DRAFT_AUTHOR.founder ? "Founder" : "You"}: ${text}`;
