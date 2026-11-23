import { isPassedToAgents } from "./is-passed-to-agents";

export const buildAgentEnvironment = (environment: NodeJS.ProcessEnv) =>
  Object.fromEntries(Object.entries(environment).filter(([name]) => isPassedToAgents(name)));
