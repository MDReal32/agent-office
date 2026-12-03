import { CLAUDE_CREDENTIAL, SETTING_OVERRIDE_VARIABLES } from "../const";
import type { SavedSettings } from "../types/saved-settings";

/**
 * The saved settings with each one an `AGENT_OFFICE_` environment variable sets replaced by it. A
 * Claude token from the environment also makes the agents sign in with it.
 */
export const applySettingOverrides = (saved: SavedSettings, environment: NodeJS.ProcessEnv): SavedSettings => {
  const overrides = Object.fromEntries(
    Object.entries(SETTING_OVERRIDE_VARIABLES)
      .map(([key, variable]) => [key, environment[variable]])
      .filter(([, value]) => value)
  );
  const settings: SavedSettings = { ...saved, ...overrides };
  if (overrides.claudeToken) {
    settings.claudeCredential = CLAUDE_CREDENTIAL.token;
  }

  return settings;
};
