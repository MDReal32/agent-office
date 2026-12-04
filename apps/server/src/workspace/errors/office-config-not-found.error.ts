export class OfficeConfigNotFoundError extends Error {
  constructor(configFile: string) {
    super(`the workspace has no office config: ${configFile} is missing`);
    this.name = "OfficeConfigNotFoundError";
  }
}
