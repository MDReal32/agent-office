import { resolve } from "node:path";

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
            OFFICE_API_URL: "http://localhost:3510",
            OFFICE_URL: "http://localhost:3010",
            OFFICE_WORKSPACE: resolve(import.meta.dirname, "src/testing/workspace"),
            OFFICE_ROOT_EMAIL: "root@example.test",
            OFFICE_ROOT_PASSWORD: "e2e-root-password",
            GITHUB_APP_CLIENT_ID: "Iv1.e2e-client-id",
            GITHUB_APP_CLIENT_SECRET: "e2e-client-secret",
            CLAUDE_CODE_OAUTH_TOKEN: "e2e-claude-token-that-is-never-used"
          }
        }
      }
    ]
  }
});
