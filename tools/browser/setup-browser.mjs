import { BROWSER_CONFIG_FILE, PROFILE_DIRECTORY } from "./const.mjs";
import { installBitwarden } from "./install-bitwarden.mjs";
import { installFirefox } from "./install-firefox.mjs";
import { readMcpPackage } from "./read-mcp-package.mjs";
import { writeBrowserConfig } from "./write-browser-config.mjs";
import { writeInitialPrefs } from "./write-initial-prefs.mjs";

const say = line => process.stdout.write(`${line}\n`);

installFirefox(readMcpPackage());
say(writeInitialPrefs(PROFILE_DIRECTORY) ? "Firefox profile created" : "Firefox profile kept as it is");
say((await installBitwarden(PROFILE_DIRECTORY)) ? "Bitwarden added" : "Bitwarden already there");
writeBrowserConfig(BROWSER_CONFIG_FILE, PROFILE_DIRECTORY);
say(`Playwright config written to ${BROWSER_CONFIG_FILE}`);
say("Done. Start Claude Code in this repository and allow the playwright server it asks about.");
