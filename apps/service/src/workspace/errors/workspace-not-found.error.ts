export class WorkspaceNotFoundError extends Error {
  constructor(workspaceRoot: string) {
    super(`OFFICE_WORKSPACE is ${workspaceRoot}, which is not a folder`);
    this.name = "WorkspaceNotFoundError";
  }
}
