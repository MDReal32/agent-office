export class WorkspaceRootNotFoundError extends Error {
  constructor(startDirectory: string) {
    super(`no workspace root (a folder holding nx.json) above ${startDirectory}`);
    this.name = "WorkspaceRootNotFoundError";
  }
}
