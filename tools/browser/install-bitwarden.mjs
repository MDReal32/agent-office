import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { BITWARDEN_DOWNLOAD_URL, BITWARDEN_ID } from "./const.mjs";

/**
 * Puts Mozilla's signed Bitwarden add-on in the profile, named by its id as Firefox expects, unless
 * it is there already. Firefox keeps it up to date from then on.
 */
export const installBitwarden = async profileDirectory => {
  const extensionsDirectory = join(profileDirectory, "extensions");
  const addonFile = join(extensionsDirectory, `${BITWARDEN_ID}.xpi`);
  if (existsSync(addonFile)) {
    return false;
  }

  const response = await fetch(BITWARDEN_DOWNLOAD_URL);
  if (!response.ok) {
    throw new Error(`addons.mozilla.org answered ${response.status} for Bitwarden`);
  }

  mkdirSync(extensionsDirectory, { recursive: true });
  writeFileSync(addonFile, Buffer.from(await response.arrayBuffer()));
  return true;
};
