import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { parseDocument } from "yaml";

import { OFFICE_CONFIG_FILE } from "../../workspace/const";

const GITHUB_ORG_PATH = ["sign-in", "github-org"];

/**
 * Sets the GitHub organization whose members may enter in the workspace's `office.yml`, keeping the
 * rest of the file, its comments included, as it was.
 */
export const writeGithubOrg = (workspaceRoot: string, githubOrg: string) => {
  const configFile = join(workspaceRoot, OFFICE_CONFIG_FILE);
  const document = parseDocument(readFileSync(configFile, "utf8"));
  document.setIn(GITHUB_ORG_PATH, githubOrg);

  writeFileSync(configFile, document.toString({ flowCollectionPadding: false }));
};
