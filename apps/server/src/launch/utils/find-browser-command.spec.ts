import { describe, expect, it } from "vitest";

import { findBrowserCommand } from "./find-browser-command";

const URL = "http://localhost:3500";

describe("findBrowserCommand", () => {
  it("opens the address with each system's own opener", () => {
    expect(findBrowserCommand("darwin", URL)).toEqual({ command: "open", args: [URL] });
    expect(findBrowserCommand("win32", URL)).toEqual({ command: "cmd", args: ["/c", "start", '""', URL] });
    expect(findBrowserCommand("linux", URL)).toEqual({ command: "xdg-open", args: [URL] });
  });
});
