export class OfficeRootNotFoundError extends Error {
  constructor(startDirectory: string) {
    super(`no office root (a folder holding nx.json) above ${startDirectory}`);
    this.name = "OfficeRootNotFoundError";
  }
}
