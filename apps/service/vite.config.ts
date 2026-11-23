import { createLibraryViteConfig } from "@example-org/dev";
import swc from "unplugin-swc";
import { defineConfig } from "vite";

export default defineConfig(
  createLibraryViteConfig("example-org.server.office", "src/main.ts").extend({
    plugins: [swc.vite()],
    resolve: {
      external: true
    }
  })
);
