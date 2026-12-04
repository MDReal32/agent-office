import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import { OFFICE_CONFIG_FILE } from "../../workspace/const";
import { STARTING_OFFICE_CONFIG } from "../const";

export const createOfficeConfig = (workspaceRoot: string) => {
  const configFile = join(workspaceRoot, OFFICE_CONFIG_FILE);
  mkdirSync(dirname(configFile), { recursive: true });
  writeFileSync(configFile, STARTING_OFFICE_CONFIG, { flag: "wx" });
};
