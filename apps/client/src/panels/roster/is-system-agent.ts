import { HR_AGENT_ID } from "@agent-office/api";

/** Whether the office can't work without this agent, so that it can be changed but not removed. */
export const isSystemAgent = (agentId: string, coordinator: string) =>
  agentId === HR_AGENT_ID || agentId === coordinator;
