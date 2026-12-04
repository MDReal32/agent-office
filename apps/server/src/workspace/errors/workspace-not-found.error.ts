import { OFFICE_CONFIG_FILE } from "../const";

export class WorkspaceNotFoundError extends Error {
  constructor(startDirectory: string) {
    super(
      `no workspace at or above ${startDirectory}: no folder holds ${OFFICE_CONFIG_FILE}; run \`agent-office setup\` to set one up`
    );
    this.name = "WorkspaceNotFoundError";
  }
}
