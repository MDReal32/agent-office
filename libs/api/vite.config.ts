import { createLibraryViteConfig } from "@example-org/dev";
import { defineConfig } from "vite";
import dts from "vite-plugin-dts";

export default defineConfig(
  createLibraryViteConfig("example-org.office-api", "src/main.ts").extend({
    plugins: [dts({ bundleTypes: true })]
  })
);
