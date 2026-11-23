import * as path from "node:path";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";

const workspaceRoot = path.resolve(import.meta.dirname, "../../..");

const OFFICE_API_PATH = "/api/office";

const ADMIN_API_PATH = "/api/admin-panel";

/**
 * The page reads the workspace-root `.env` like every other app. `OFFICE_URL` is where the page is
 * served, so the dev server takes its port from it. `OFFICE_API_URL` is the office service, which only
 * answers requests whose `Host` is loopback and has no CORS, so the dev server proxies `/api/office` to
 * it with `changeOrigin`. Founders sign in with their admin panel accounts, and the admin panel API allows
 * CORS only from its own web client, so `/api/admin-panel` is proxied to `ADMIN_API_URL` too. The proxy
 * never adds a token: the page sends the signed-in admin's own, so another site that posts to this
 * origin still gets a 401.
 */
export default defineConfig(({ command, mode }) => {
  const config = {
    plugins: [react(), tailwindcss()],
    build: {
      outDir: "build"
    }
  };
  if (command !== "serve") {
    return config;
  }

  const { OFFICE_URL, OFFICE_API_URL, ADMIN_API_URL } = loadEnv(mode, workspaceRoot, "");
  if (!OFFICE_URL || !OFFICE_API_URL || !ADMIN_API_URL) {
    throw new Error(
      "OFFICE_URL, OFFICE_API_URL and ADMIN_API_URL must be set in the workspace-root .env to run the office page's dev server."
    );
  }

  return {
    ...config,
    server: {
      port: Number(new URL(OFFICE_URL).port),
      strictPort: true,
      proxy: {
        [OFFICE_API_PATH]: {
          target: OFFICE_API_URL,
          changeOrigin: true
        },
        [ADMIN_API_PATH]: {
          target: ADMIN_API_URL,
          changeOrigin: true
        }
      }
    }
  };
});
