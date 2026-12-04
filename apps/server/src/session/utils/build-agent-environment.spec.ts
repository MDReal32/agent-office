import { describe, expect, it } from "vitest";

import { buildAgentEnvironment } from "./build-agent-environment";

describe("buildAgentEnvironment", () => {
  it("withholds the office's own settings", () => {
    const environment = buildAgentEnvironment(
      { PATH: "/bin", AGENT_OFFICE_GITHUB_CLIENT_SECRET: "secret", DATABASE_URL: "postgres://" },
      { claudeCredential: "login" }
    );

    expect(environment).toEqual({ PATH: "/bin" });
  });

  it("drops a Claude token left in the environment when the agents use this machine's login", () => {
    const environment = buildAgentEnvironment(
      { CLAUDE_CODE_OAUTH_TOKEN: "from-the-shell", CLAUDE_CONFIG_DIR: "/claude" },
      { claudeCredential: "login" }
    );

    expect(environment).toEqual({ CLAUDE_CONFIG_DIR: "/claude" });
  });

  it("signs the agents in with the saved token, over one left in the environment", () => {
    const environment = buildAgentEnvironment(
      { CLAUDE_CODE_OAUTH_TOKEN: "from-the-shell" },
      { claudeCredential: "token", claudeToken: "saved-token" }
    );

    expect(environment).toEqual({ CLAUDE_CODE_OAUTH_TOKEN: "saved-token" });
  });
});
