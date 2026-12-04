import { OFFICE_CONFIG_FILE } from "../const";

export class WorkspaceNotFoundError extends Error {
  constructor(startDirectory: string) {
    super(
      `no workspace at or above ${startDirectory}: run the office inside a repository that holds ${OFFICE_CONFIG_FILE}`
    );
    this.name = "WorkspaceNotFoundError";
  }
}
