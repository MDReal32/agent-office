import swc from "unplugin-swc";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [swc.vite()],
  resolve: {
    external: true
  },
  build: {
    ssr: true,
    outDir: "build",
    lib: {
      entry: {
        "agent-office.service": "src/main.ts",
        "agent-office.setup": "src/setup/main.ts"
      },
      formats: ["es"]
    }
  }
});
