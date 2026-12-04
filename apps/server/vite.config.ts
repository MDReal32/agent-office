import swc from "unplugin-swc";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [swc.vite()],
  resolve: {
    external: true,
    noExternal: ["@agent-office/api"]
  },
  build: {
    ssr: true,
    outDir: "build",
    lib: {
      entry: {
        "agent-office.server": "src/main.ts",
        "agent-office.setup": "src/setup/main.ts"
      },
      formats: ["es"]
    }
  }
});
