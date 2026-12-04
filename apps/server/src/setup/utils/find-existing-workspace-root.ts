import { WorkspaceNotFoundError } from "../../workspace/errors/workspace-not-found.error";
import { findWorkspaceRoot } from "../../workspace/utils/find-workspace-root";

/**
 * The nearest workspace with an `office.yml` at or above `startDirectory`, or null when there is none.
 */
export const findExistingWorkspaceRoot = (startDirectory: string) => {
  try {
    return findWorkspaceRoot(startDirectory);
  } catch (error) {
    if (error instanceof WorkspaceNotFoundError) {
      return null;
    }

    throw error;
  }
};
