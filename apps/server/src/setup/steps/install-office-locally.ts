import {
  DEPENDENCIES_DIRECTORY,
  DEPENDENCIES_IGNORE_LINES,
  OFFICE_PACKAGE_NAME,
  OFFICE_PACKAGE_VARIABLE
} from "../const";
import type { OfficePackage } from "../types/office-package";
import type { Prompter } from "../types/prompter";
import { createWorkspaceManifest } from "../utils/create-workspace-manifest";
import { detectPackageManager } from "../utils/detect-package-manager";
import { ignoreInGit } from "../utils/ignore-in-git";
import { installOfficePackage } from "../utils/install-office-package";
import { readWorkspaceManifest } from "../utils/read-workspace-manifest";
import { withOfficeScripts } from "../utils/with-office-scripts";
import { writeWorkspaceManifest } from "../utils/write-workspace-manifest";

/**
 * Installs the office into the workspace as a dev dependency, with the workspace's package manager,
 * and adds its scripts, so everyone who clones the workspace runs the same version. An office run from
 * a checkout of its repository installs nothing.
 */
export const installOfficeLocally = async (
  prompter: Prompter,
  workspaceRoot: string,
  officePackage: OfficePackage,
  environment: NodeJS.ProcessEnv
) => {
  if (officePackage.name !== OFFICE_PACKAGE_NAME) {
    prompter.say("The office runs from a checkout of its repository, so it isn't installed into the workspace.");
    return;
  }

  if (createWorkspaceManifest(workspaceRoot)) {
    prompter.say("Created a package.json to hold the office");
  }

  const before = readWorkspaceManifest(workspaceRoot);
  const installed = before.devDependencies?.[OFFICE_PACKAGE_NAME] ?? before.dependencies?.[OFFICE_PACKAGE_NAME];
  if (installed) {
    prompter.say(`Kept the workspace's ${OFFICE_PACKAGE_NAME} ${installed}`);
  } else {
    const manager = detectPackageManager(workspaceRoot, before);
    const packageSpec = environment[OFFICE_PACKAGE_VARIABLE] ?? `${officePackage.name}@${officePackage.version}`;
    prompter.say(`Installing ${packageSpec} with ${manager}…`);
    await installOfficePackage(workspaceRoot, manager, packageSpec);
  }

  const { manifest, added } = withOfficeScripts(readWorkspaceManifest(workspaceRoot));
  if (added.length > 0) {
    writeWorkspaceManifest(workspaceRoot, manifest);
    prompter.say(`Added the scripts ${added.join(" and ")} to package.json`);
  }

  if (await ignoreInGit(workspaceRoot, DEPENDENCIES_DIRECTORY, DEPENDENCIES_IGNORE_LINES)) {
    prompter.say(`Added ${DEPENDENCIES_DIRECTORY} to the workspace's .gitignore`);
  }
};
