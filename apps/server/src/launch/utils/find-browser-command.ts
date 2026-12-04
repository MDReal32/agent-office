import type { BrowserCommand } from "../types/browser-command";

/**
 * How each system opens an address in its default browser. Windows' `start` takes its first quoted
 * argument as a window title, hence the empty one.
 */
export const findBrowserCommand = (platform: NodeJS.Platform, url: string): BrowserCommand => {
  if (platform === "darwin") {
    return { command: "open", args: [url] };
  }

  if (platform === "win32") {
    return { command: "cmd", args: ["/c", "start", '""', url] };
  }

  return { command: "xdg-open", args: [url] };
};
