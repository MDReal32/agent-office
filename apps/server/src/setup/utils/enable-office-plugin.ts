import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import { CLAUDE_SETTINGS_FILE, PLUGIN_ID, PLUGIN_MARKETPLACE } from "../const";
import type { MarketplaceSource } from "../types/marketplace-source";
import { keepsListedMarketplace } from "./keeps-listed-marketplace";
import { readClaudeSettings } from "./read-claude-settings";

/**
 * Lists the office's plugin marketplace and enables the plugin in the workspace's Claude Code
 * settings. A marketplace or plugin the workspace already set is left alone, except an entry for the
 * office's npm package, which follows the office's version. Answers whether it changed them.
 */
export const enableOfficePlugin = (workspaceRoot: string, source: MarketplaceSource) => {
  const settingsFile = join(workspaceRoot, CLAUDE_SETTINGS_FILE);
  const settings = readClaudeSettings(settingsFile);
  const listed = settings.extraKnownMarketplaces[PLUGIN_MARKETPLACE];
  const marketplace = keepsListedMarketplace(listed, source) ? listed : { source };
  const enabled = settings.enabledPlugins[PLUGIN_ID] ?? true;
  if (JSON.stringify(marketplace) === JSON.stringify(listed) && settings.enabledPlugins[PLUGIN_ID] !== undefined) {
    return false;
  }

  const changed = {
    ...settings,
    extraKnownMarketplaces: { ...settings.extraKnownMarketplaces, [PLUGIN_MARKETPLACE]: marketplace },
    enabledPlugins: { ...settings.enabledPlugins, [PLUGIN_ID]: enabled }
  };
  mkdirSync(dirname(settingsFile), { recursive: true });
  writeFileSync(settingsFile, `${JSON.stringify(changed, null, 2)}\n`);

  return true;
};
