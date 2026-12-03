import swc from "unplugin-swc";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [swc.vite()],
  test: {
    projects: [
      {
        test: {
          name: "unit",
          include: ["src/**/*.spec.ts"]
        }
      },
      {
        test: {
          name: "e2e",
          include: ["src/**/*.e2e-spec.ts"],
          env: {
            AGENT_OFFICE_URL: "http://localhost:3500",
            AGENT_OFFICE_GITHUB_CLIENT_ID: "Iv1.e2e-client-id",
            AGENT_OFFICE_GITHUB_CLIENT_SECRET: "e2e-client-secret",
            AGENT_OFFICE_CLAUDE_TOKEN: "e2e-claude-token-that-is-never-used"
          }
        }
      }
    ]
  }
});
