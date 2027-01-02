import { defineConfig } from "vite";
import dts from "vite-plugin-dts";

export default defineConfig({
  plugins: [dts({ bundleTypes: true })],
  build: {
    ssr: true,
    outDir: "build",
    lib: {
      entry: { "agent-office.api": "src/main.ts" },
      formats: ["es"]
    }
  }
});
