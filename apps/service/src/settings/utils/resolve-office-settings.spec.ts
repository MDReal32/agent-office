import { describe, expect, it } from "vitest";

import { SettingsInvalidError } from "../errors/settings-invalid.error";
import { resolveOfficeSettings } from "./resolve-office-settings";

describe("resolveOfficeSettings", () => {
  it("defaults the address, the GitHub host and the Claude sign-in", () => {
    expect(resolveOfficeSettings({}, {})).toEqual({
      officeUrl: "http://localhost:3500",
      githubHost: "github.com",
      claudeCredential: "login"
    });
  });

  it("lets an AGENT_OFFICE_ variable override a saved setting, and nothing else", () => {
    const settings = resolveOfficeSettings(
      { officeUrl: "http://localhost:4100", githubClientId: "Iv1.saved" },
      {
        AGENT_OFFICE_URL: "http://127.0.0.1:4200",
        GITHUB_APP_CLIENT_ID: "Iv1.the-workspace-own",
        CLAUDE_CODE_OAUTH_TOKEN: "the-shell-own"
      }
    );

    expect(settings).toMatchObject({ officeUrl: "http://127.0.0.1:4200", githubClientId: "Iv1.saved" });
    expect(settings.claudeToken).toBeUndefined();
  });

  it("signs the agents in with a Claude token from the environment", () => {
    expect(resolveOfficeSettings({}, { AGENT_OFFICE_CLAUDE_TOKEN: "token" })).toMatchObject({
      claudeCredential: "token",
      claudeToken: "token"
    });
  });

  it("refuses an address off this machine, a host with a path and a token sign-in without a token", () => {
    expect(() => resolveOfficeSettings({ officeUrl: "http://example.com" }, {})).toThrow(SettingsInvalidError);
    expect(() => resolveOfficeSettings({ githubHost: "https://github.com/login" }, {})).toThrow(SettingsInvalidError);
    expect(() => resolveOfficeSettings({ claudeCredential: "token" }, {})).toThrow(SettingsInvalidError);
  });
});
