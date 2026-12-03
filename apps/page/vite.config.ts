import * as path from "node:path";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";

const officeRoot = path.resolve(import.meta.dirname, "../..");

const OFFICE_API_PATH = "/api/office";

const DEV_SERVER_PORT = 3000;

const DEFAULT_OFFICE_URL = "http://localhost:3500";

/**
 * The page's dev server runs on port 3000 and proxies the API to the office at `AGENT_OFFICE_URL`, from
 * the office's own `.env` or port 3500. The office service only
 * answers requests whose `Host` is loopback and has no CORS, so the dev server proxies `/api/office` to
 * it with `changeOrigin`. The proxy never adds a token: the page sends the signed-in founder's own, so
 * another site that posts to this origin still gets a 401.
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

  const { AGENT_OFFICE_URL = DEFAULT_OFFICE_URL } = loadEnv(mode, officeRoot, "");

  return {
    ...config,
    server: {
      port: DEV_SERVER_PORT,
      strictPort: true,
      proxy: {
        [OFFICE_API_PATH]: {
          target: AGENT_OFFICE_URL,
          changeOrigin: true
        }
      }
    }
  };
});
