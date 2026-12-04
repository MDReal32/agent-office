import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { enableOfficePlugin } from "./enable-office-plugin";

const DIRECTORY_SOURCE = { source: "directory" as const, path: "/opt/agent-office" };

const npmSource = (version: string) => ({ source: "npm" as const, package: "@agent-office/cli", version });

const createWorkspace = (settings?: object) => {
  const workspace = mkdtempSync(join(tmpdir(), "office-plugin-"));
  if (settings) {
    mkdirSync(join(workspace, ".claude"));
    writeFileSync(join(workspace, ".claude/settings.json"), JSON.stringify(settings));
  }
  return workspace;
};

const readSettings = (workspace: string) => JSON.parse(readFileSync(join(workspace, ".claude/settings.json"), "utf8"));

describe("enableOfficePlugin", () => {
  it("adds the marketplace and the plugin next to the workspace's own settings", () => {
    const workspace = createWorkspace({ env: { A: "1" }, enabledPlugins: { "nx@nx": true } });

    expect(enableOfficePlugin(workspace, DIRECTORY_SOURCE)).toBe(true);
    expect(readSettings(workspace)).toEqual({
      env: { A: "1" },
      extraKnownMarketplaces: { "agent-office": { source: DIRECTORY_SOURCE } },
      enabledPlugins: { "nx@nx": true, "agent-office@agent-office": true }
    });
  });

  it("leaves a marketplace and a plugin the workspace already set as they are", () => {
    const settings = {
      extraKnownMarketplaces: { "agent-office": { source: { source: "github", repo: "example-org/agent-office" } } },
      enabledPlugins: { "agent-office@agent-office": false }
    };
    const workspace = createWorkspace(settings);

    expect(enableOfficePlugin(workspace, DIRECTORY_SOURCE)).toBe(false);
    expect(readSettings(workspace)).toEqual(settings);
  });

  it("keeps the office's npm marketplace at the version setup runs", () => {
    const workspace = createWorkspace({
      extraKnownMarketplaces: { "agent-office": { source: npmSource("1.0.0") } },
      enabledPlugins: { "agent-office@agent-office": true }
    });

    expect(enableOfficePlugin(workspace, npmSource("1.0.0"))).toBe(false);
    expect(enableOfficePlugin(workspace, npmSource("1.1.0"))).toBe(true);
    expect(readSettings(workspace).extraKnownMarketplaces).toEqual({ "agent-office": { source: npmSource("1.1.0") } });
  });
});
