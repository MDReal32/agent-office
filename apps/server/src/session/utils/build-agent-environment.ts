import { CLAUDE_CREDENTIAL } from "../../settings/const";
import type { OfficeSettings } from "../../settings/types/office-settings";
import { CLAUDE_TOKEN_VARIABLE } from "../const";
import { isPassedToAgents } from "./is-passed-to-agents";

/**
 * What the agents' Claude Code sees of the environment, with the Claude credential setup chose,
 * never one left in the environment.
 */
export const buildAgentEnvironment = (
  environment: NodeJS.ProcessEnv,
  settings: Pick<OfficeSettings, "claudeCredential" | "claudeToken">
) => {
  const passed = Object.fromEntries(
    Object.entries(environment).filter(([name]) => isPassedToAgents(name) && name !== CLAUDE_TOKEN_VARIABLE)
  );
  const claudeToken = settings.claudeCredential === CLAUDE_CREDENTIAL.token ? settings.claudeToken : undefined;

  return claudeToken ? { ...passed, [CLAUDE_TOKEN_VARIABLE]: claudeToken } : passed;
};
