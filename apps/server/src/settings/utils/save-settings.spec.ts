import { describe, expect, it } from "vitest";

import { openTestDatabase } from "../../database/testing/open-test-database";
import { readSavedSettings } from "./read-saved-settings";
import { saveSettings } from "./save-settings";

describe("saveSettings", () => {
  it("saves the settings and reads them back", () => {
    const database = openTestDatabase();
    saveSettings(database, { officeUrl: "http://localhost:4100", claudeCredential: "token", claudeToken: "token" });

    expect(readSavedSettings(database)).toEqual({
      officeUrl: "http://localhost:4100",
      claudeCredential: "token",
      claudeToken: "token"
    });
  });

  it("removes a setting the new answers leave out", () => {
    const database = openTestDatabase();
    saveSettings(database, { claudeCredential: "token", claudeToken: "token" });
    saveSettings(database, { claudeCredential: "login" });

    expect(readSavedSettings(database)).toEqual({ claudeCredential: "login" });
  });
});
