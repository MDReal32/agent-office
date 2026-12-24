import { cpSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { PACKAGES_DIRECTORY, PLUGIN_PACKAGE_NAME, REPOSITORY_ROOT } from "./constants.js";
import { writeManifest } from "./write-manifest.js";

const PLUGIN_CONTENTS = [".claude-plugin", "hooks"];

/**
 * The plugin's package. Its own manifest carries the office's version too, which is how Claude Code
 * tells a newer plugin.
 */
export const writePluginPackage = version => {
  const directory = join(PACKAGES_DIRECTORY, "plugin");
  for (const path of PLUGIN_CONTENTS) {
    cpSync(join(REPOSITORY_ROOT, "plugin", path), join(directory, path), { recursive: true });
  }
  const pluginManifestFile = join(directory, ".claude-plugin", "plugin.json");
  const pluginManifest = { ...JSON.parse(readFileSync(pluginManifestFile, "utf8")), version };
  writeFileSync(pluginManifestFile, `${JSON.stringify(pluginManifest, null, 2)}\n`);
  writeManifest(directory, {
    name: PLUGIN_PACKAGE_NAME,
    version,
    description: pluginManifest.description
  });

  return directory;
};
