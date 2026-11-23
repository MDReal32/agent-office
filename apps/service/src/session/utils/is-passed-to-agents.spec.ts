import { describe, expect, it } from "vitest";

import { isPassedToAgents } from "./is-passed-to-agents";

describe("isPassedToAgents", () => {
  it.each(["PATH", "Path", "USERPROFILE", "SystemRoot", "CLAUDE_CODE_OAUTH_TOKEN", "CLAUDE_CONFIG_DIR"])(
    "passes %s",
    name => {
      expect(isPassedToAgents(name)).toBe(true);
    }
  );

  it.each(["DATABASE_URL", "OFFICE_API_TOKEN", "POSTGRES_PASSWORD", "ADMIN_JWT_SECRET", "NODE_OPTIONS"])(
    "withholds %s",
    name => {
      expect(isPassedToAgents(name)).toBe(false);
    }
  );
});
