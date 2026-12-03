import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";

/**
 * The Playwright MCP server's config: Firefox, in a window, with the profile at its absolute path.
 * Written on every run, so moving the repository and running the setup again fixes the path.
 */
export const writeBrowserConfig = (configFile, profileDirectory) => {
  const config = {
    browser: {
      browserName: "firefox",
      userDataDir: profileDirectory,
      launchOptions: { headless: false }
    }
  };
  mkdirSync(dirname(configFile), { recursive: true });
  writeFileSync(configFile, `${JSON.stringify(config, null, 2)}\n`);
};
