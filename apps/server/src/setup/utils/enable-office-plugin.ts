import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import { CLAUDE_SETTINGS_FILE, PLUGIN_ID, PLUGIN_MARKETPLACE } from "../const";
import { readClaudeSettings } from "./read-claude-settings";

/**
 * Lists this checkout as the plugin's marketplace and enables the plugin in the workspace's Claude Code
 * settings, leaving either alone when the workspace already has it. Answers whether it changed them.
 */
export const enableOfficePlugin = (workspaceRoot: string, officeRoot: string) => {
  const settingsFile = join(workspaceRoot, CLAUDE_SETTINGS_FILE);
  const settings = readClaudeSettings(settingsFile);
  const hasMarketplace = PLUGIN_MARKETPLACE in settings.extraKnownMarketplaces;
  const hasPlugin = PLUGIN_ID in settings.enabledPlugins;
  if (hasMarketplace && hasPlugin) {
    return false;
  }

  const enabled = {
    ...settings,
    extraKnownMarketplaces: {
      ...settings.extraKnownMarketplaces,
      [PLUGIN_MARKETPLACE]: settings.extraKnownMarketplaces[PLUGIN_MARKETPLACE] ?? {
        source: { source: "directory", path: officeRoot }
      }
    },
    enabledPlugins: { ...settings.enabledPlugins, [PLUGIN_ID]: settings.enabledPlugins[PLUGIN_ID] ?? true }
  };
  mkdirSync(dirname(settingsFile), { recursive: true });
  writeFileSync(settingsFile, `${JSON.stringify(enabled, null, 2)}\n`);

  return true;
};
