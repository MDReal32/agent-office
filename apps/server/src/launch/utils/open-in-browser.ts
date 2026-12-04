import { spawn } from "node:child_process";

import { Logger } from "@nestjs/common";

import { findBrowserCommand } from "./find-browser-command";

/**
 * Opens the office in the default browser without waiting for it. A machine with no browser only
 * logs a warning, since the office runs either way.
 */
export const openInBrowser = (url: string) => {
  const logger = new Logger("OfficeLaunch");
  const { command, args } = findBrowserCommand(process.platform, url);
  const opener = spawn(command, args, { detached: true, stdio: "ignore" });
  opener.on("error", error => {
    logger.warn({ message: "couldn't open the office in a browser", url, error: error.message });
  });
  opener.unref();
};
