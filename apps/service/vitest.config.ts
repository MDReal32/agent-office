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
            OFFICE_API_URL: "http://localhost:3506",
            OFFICE_API_TOKEN: "e2e-office-token-that-is-only-for-tests-0001",
            CLAUDE_CODE_OAUTH_TOKEN: "e2e-claude-token-that-is-never-used"
          }
        }
      }
    ]
  }
});
