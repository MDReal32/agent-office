import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { INITIAL_PREFS } from "./const.mjs";

const toPrefLine = ([name, value]) => `user_pref(${JSON.stringify(name)}, ${JSON.stringify(value)});`;

/**
 * Only a profile Firefox has never opened gets these, so a setting changed by hand later is never
 * set back.
 */
export const writeInitialPrefs = profileDirectory => {
  const prefsFile = join(profileDirectory, "prefs.js");
  if (existsSync(prefsFile)) {
    return false;
  }

  mkdirSync(profileDirectory, { recursive: true });
  writeFileSync(prefsFile, `${Object.entries(INITIAL_PREFS).map(toPrefLine).join("\n")}\n`);
  return true;
};
