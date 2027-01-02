import { homedir } from "node:os";
import { join } from "node:path";

export const REPOSITORY_ROOT = join(import.meta.dirname, "..", "..");

export const MCP_CONFIG_FILE = join(REPOSITORY_ROOT, ".mcp.json");

/**
 * In the home folder, outside any checkout, so one profile serves every clone and no git command can
 * remove it.
 */
export const PLAYWRIGHT_DIRECTORY = join(homedir(), ".playwright-mcp");

export const PROFILE_DIRECTORY = join(PLAYWRIGHT_DIRECTORY, "firefox-profile");

/**
 * Written by the setup with this machine's absolute profile path, which a committed file could not hold.
 */
export const BROWSER_CONFIG_FILE = join(PLAYWRIGHT_DIRECTORY, "firefox.json");

export const BITWARDEN_ID = "{446900e4-71c2-419f-a6a7-df9c091e268b}";

export const BITWARDEN_DOWNLOAD_URL =
  "https://addons.mozilla.org/firefox/downloads/latest/bitwarden-password-manager/latest.xpi";

/**
 * Written once, into a new profile's `prefs.js`, so Firefox starts with them and keeps whatever is
 * changed by hand afterwards. The two extension settings let Firefox enable an add-on placed in the
 * profile's `extensions` folder.
 */
export const INITIAL_PREFS = {
  "extensions.autoDisableScopes": 0,
  "extensions.enabledScopes": 15,
  "sidebar.revamp": true,
  "sidebar.verticalTabs": true,
  "sidebar.position_start": true,
  "sidebar.visibility": "always-show",
  "sidebar.main.tools": BITWARDEN_ID
};
