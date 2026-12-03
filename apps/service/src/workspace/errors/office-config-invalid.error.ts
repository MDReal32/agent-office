export class OfficeConfigInvalidError extends Error {
  constructor(configFile: string, problem: string, options?: ErrorOptions) {
    super(`the office config ${configFile} is invalid: ${problem}`, options);
    this.name = "OfficeConfigInvalidError";
  }
}
