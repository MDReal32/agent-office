import { OFFICE_CONFIG_FILE } from "../../workspace/const";
import { CONFIRM_CHOICES } from "../const";
import { SetupStoppedError } from "../errors/setup-stopped.error";
import type { Prompter } from "../types/prompter";
import { createOfficeConfig } from "../utils/create-office-config";
import { findExistingWorkspaceRoot } from "../utils/find-existing-workspace-root";
import { findNewWorkspaceRoot } from "../utils/find-new-workspace-root";

/**
 * The workspace setup runs in: the nearest one with an `office.yml`, or, when there is none and the
 * owner agrees, a new one at the root of the git checkout or Node monorepo setup runs in, or the
 * folder itself, with a starting `office.yml`.
 */
export const locateWorkspace = async (prompter: Prompter, startDirectory: string) => {
  const existing = findExistingWorkspaceRoot(startDirectory);
  if (existing) {
    return existing;
  }

  const workspaceRoot = await findNewWorkspaceRoot(startDirectory);
  prompter.say(`No office here yet. Setup would make ${workspaceRoot} its workspace.`);
  if ((await prompter.choose("Set up an office here?", [...CONFIRM_CHOICES], "yes")) === "no") {
    throw new SetupStoppedError();
  }

  createOfficeConfig(workspaceRoot);
  prompter.say(`Created ${OFFICE_CONFIG_FILE}`);

  return workspaceRoot;
};
