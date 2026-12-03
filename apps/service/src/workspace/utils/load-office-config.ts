import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { parse } from "yaml";

import { OFFICE_CONFIG_FILE } from "../const";
import { OfficeConfigInvalidError } from "../errors/office-config-invalid.error";
import { OfficeConfigNotFoundError } from "../errors/office-config-not-found.error";
import { officeConfigSchema } from "../schema/office-config.schema";
import { describeConfigIssue } from "./describe-config-issue";

const parseYaml = (configFile: string, text: string): unknown => {
  try {
    return parse(text);
  } catch (error) {
    throw new OfficeConfigInvalidError(configFile, "it is not valid YAML", { cause: error });
  }
};

export const loadOfficeConfig = (workspaceRoot: string) => {
  const configFile = join(workspaceRoot, OFFICE_CONFIG_FILE);
  if (!existsSync(configFile)) {
    throw new OfficeConfigNotFoundError(configFile);
  }

  const parsed = officeConfigSchema.safeParse(parseYaml(configFile, readFileSync(configFile, "utf8")));
  if (!parsed.success) {
    throw new OfficeConfigInvalidError(configFile, describeConfigIssue(parsed.error));
  }

  return parsed.data;
};
