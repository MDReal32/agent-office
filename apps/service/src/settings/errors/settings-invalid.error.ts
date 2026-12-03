export class SettingsInvalidError extends Error {
  constructor(issues: string, options?: ErrorOptions) {
    super(`The office's settings are invalid:\n${issues}\nRun \`agent-office setup\` to fix them.`, options);
    this.name = "SettingsInvalidError";
  }
}
